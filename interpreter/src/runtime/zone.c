/* The time zone of the system. On Linux it is read once: the file `TZ` names, or /etc/localtime, kept as it lies (TZif,
   RFC 9636), and the rule at its end, by which the clocks change after the last moment it lists (choice 4371). glibc's
   `localtime_r` reads the file once too, but takes a lock for each moment, and reads the text of the rule anew for one
   after the last. What the files of the IANA database do not hold is left to it: a `TZ` that is a rule itself, leap
   seconds, a file of another form. macOS follows a zone that is set while a program runs, so it is asked there each
   time; `-DSG_OWN_ZONE` has the file read there too, for the test of this code. */
#if defined(_WIN32)
/* `System.offsetAt(seconds)`: the seconds the time zone of the system is ahead of UTC then, by the
   rules Windows keeps for that year; 0 when Windows does not say. `TZ` is not read. */
static int32_t sg_local_offset(int64_t seconds) {
    int64_t units = seconds * 10000000 + INT64_C(116444736000000000);
    FILETIME at = { (DWORD)(uint64_t)units, (DWORD)((uint64_t)units >> 32) }, there;
    SYSTEMTIME utc, local;
    DYNAMIC_TIME_ZONE_INFORMATION zone;
    if (units < 0 || !FileTimeToSystemTime(&at, &utc)) return 0;
    if (GetDynamicTimeZoneInformation(&zone) == TIME_ZONE_ID_INVALID) return 0;
    if (!SystemTimeToTzSpecificLocalTimeEx(&zone, &utc, &local) || !SystemTimeToFileTime(&local, &there)) return 0;
    int64_t later = (int64_t)(((uint64_t)there.dwHighDateTime << 32) | there.dwLowDateTime);
    return (int32_t)((later - units) / 10000000);
}
#else
#if defined(__linux__) || defined(SG_OWN_ZONE)
#define SG_ZONE 1
#include <fcntl.h>
#include <pthread.h>
#include <sys/stat.h>
#if defined(__linux__)
#include <sys/auxv.h>
#endif
/* A change by the rule: the `week`-th `day` (Sunday 0) of `month`, 5 for the last, `seconds` after its midnight. */
typedef struct { int32_t month, week, day, seconds; } sg_zone_change;
typedef struct {
    const uint8_t* moments; /* when the offset changes, 8 bytes each */
    const uint8_t* kinds;   /* the number of the type that starts then, a byte each */
    const uint8_t* types;   /* 6 bytes each, the offset in the first 4 */
    int64_t count;
    int32_t before;         /* the offset before the first moment */
    int32_t usual, summer;  /* the offsets after the last one, by the rule */
    bool changes;           /* whether the rule has two */
    sg_zone_change starts, ends;
} sg_zone;
static sg_zone sg_zone_read;
static bool sg_zone_known;
static pthread_once_t sg_zone_once = PTHREAD_ONCE_INIT;

static inline uint32_t sg_zone_four(const uint8_t* p) { return (uint32_t)p[0] << 24 | (uint32_t)p[1] << 16 | (uint32_t)p[2] << 8 | p[3]; }
static inline int64_t sg_zone_moment(const sg_zone* zone, int64_t i) {
    return (int64_t)((uint64_t)sg_zone_four(zone->moments + i * 8) << 32 | sg_zone_four(zone->moments + i * 8 + 4));
}
static inline int32_t sg_zone_type(const sg_zone* zone, int64_t i) { return (int32_t)sg_zone_four(zone->types + (int64_t)zone->kinds[i] * 6); }

/* The parts of a rule, as `CET-1CEST,M3.5.0,M10.5.0/3`: each moves `*at` past what it reads, or gives false. */
static bool sg_zone_number(const char** at, int32_t most, int32_t* number) {
    if (**at < '0' || **at > '9') return false;
    for (*number = 0; **at >= '0' && **at <= '9'; ++*at) {
        *number = *number * 10 + (**at - '0');
        if (*number > most) return false;
    }
    return true;
}
static bool sg_zone_name(const char** at) {
    const char* from = *at;
    if (**at == '<') {
        while (**at && **at != '>') ++*at;
        return *(*at)++ == '>';
    }
    while ((**at >= 'A' && **at <= 'Z') || (**at >= 'a' && **at <= 'z')) ++*at;
    return *at - from >= 3;
}
static bool sg_zone_time(const char** at, int32_t* seconds) {
    int32_t sign = **at == '-' ? -1 : 1, hours, minutes = 0, rest = 0;
    if (**at == '-' || **at == '+') ++*at;
    if (!sg_zone_number(at, 167, &hours)) return false;
    if (**at == ':' && (++*at, !sg_zone_number(at, 59, &minutes))) return false;
    if (**at == ':' && (++*at, !sg_zone_number(at, 59, &rest))) return false;
    *seconds = sign * (hours * 3600 + minutes * 60 + rest);
    return true;
}
static bool sg_zone_day(const char** at, sg_zone_change* change) {
    change->seconds = 7200;
    return *(*at)++ == ',' && *(*at)++ == 'M' && sg_zone_number(at, 12, &change->month) && change->month > 0 && *(*at)++ == '.'
        && sg_zone_number(at, 5, &change->week) && change->week > 0 && *(*at)++ == '.' && sg_zone_number(at, 6, &change->day)
        && (**at != '/' || (++*at, sg_zone_time(at, &change->seconds)));
}
static bool sg_zone_rule(sg_zone* zone, const char* at) {
    if (!sg_zone_name(&at) || !sg_zone_time(&at, &zone->usual)) return false;
    /* A rule counts the hours a place is behind UTC. */
    zone->usual = -zone->usual;
    zone->changes = *at != 0;
    if (!zone->changes) return true;
    if (!sg_zone_name(&at)) return false;
    zone->summer = zone->usual + 3600;
    if (*at != ',') {
        if (!sg_zone_time(&at, &zone->summer)) return false;
        zone->summer = -zone->summer;
    }
    return sg_zone_day(&at, &zone->starts) && sg_zone_day(&at, &zone->ends) && *at == 0;
}

/* The zone of a file of `size` bytes, after which a zero stands. */
static bool sg_zone_take(sg_zone* zone, char* file, int64_t size) {
    const uint8_t* from = (const uint8_t*)file;
    /* Two blocks, the first of moments in 4 bytes, for programs of old, and the second in 8. */
    int64_t of_utc = 0, of_standard = 0, leaps = 0, types = 0, names = 0, at = 0;
    for (int64_t wide = 4; wide <= 8; wide += 4) {
        const uint8_t* head = from + at;
        if (size - at < 44 || memcmp(head, "TZif", 4) != 0 || head[4] < '2') return false;
        of_utc = sg_zone_four(head + 20); of_standard = sg_zone_four(head + 24); leaps = sg_zone_four(head + 28);
        zone->count = sg_zone_four(head + 32); types = sg_zone_four(head + 36); names = sg_zone_four(head + 40);
        zone->moments = head + 44;
        at += 44 + zone->count * (wide + 1) + types * 6 + names + leaps * (wide + 4) + of_standard + of_utc;
        if (at > size) return false;
    }
    zone->kinds = zone->moments + zone->count * 8;
    zone->types = zone->kinds + zone->count;
    if (leaps != 0 || types == 0) return false;
    for (int64_t i = 0; i < zone->count; i++)
        if (zone->kinds[i] >= types || (i > 0 && sg_zone_moment(zone, i) <= sg_zone_moment(zone, i - 1))) return false;
    /* Before the first moment the first type that is no summer time holds, as in glibc. */
    int64_t first = 0;
    while (first < types && zone->types[first * 6 + 4]) first++;
    zone->before = (int32_t)sg_zone_four(zone->types + (first < types ? first : 0) * 6);
    /* The rule stands between two ends of a line. */
    if (at >= size || file[at] != '\n') return false;
    char* rule = file + at + 1;
    char* end = strchr(rule, '\n');
    if (!end) return false;
    *end = 0;
    return sg_zone_rule(zone, rule);
}
static void sg_zone_begin(void) {
    enum { SG_ZONE_MOST = 65536 };
    /* A program with the rights of another user is not told by its user which file to read: glibc has rules for it. */
#if defined(__linux__)
    if (getauxval(AT_SECURE)) return;
#endif
    const char* name = getenv("TZ");
    if (name && *name == ':') name++;
    /* An empty `TZ` is UTC, and so is a machine that says nothing of its place. */
    if (name && !*name) { sg_zone_known = true; return; }
    char path[4096];
    const char* folder = getenv("TZDIR");
    if (!name || *name == '/') folder = "";
    else if (!folder || !*folder) folder = "/usr/share/zoneinfo";
    int length = snprintf(path, sizeof path, "%s%s%s", folder, *folder ? "/" : "", name ? name : "/etc/localtime");
    if (length < 0 || (size_t)length >= sizeof path) return;
    int file = open(path, O_RDONLY | O_CLOEXEC | O_NONBLOCK);
    if (file < 0) { sg_zone_known = !name && errno == ENOENT; return; }
    struct stat about;
    char* bytes = fstat(file, &about) == 0 && S_ISREG(about.st_mode) && about.st_size <= SG_ZONE_MOST ? malloc((size_t)about.st_size + 1) : NULL;
    int64_t size = 0;
    while (bytes && size < about.st_size) {
        ssize_t got = read(file, bytes + size, (size_t)(about.st_size - size));
        if (got < 0 && errno == EINTR) continue;
        if (got <= 0) break;
        size += got;
    }
    close(file);
    if (bytes) bytes[size] = 0;
    if (bytes && sg_zone_take(&sg_zone_read, bytes, size)) {
        SG_KEPT(1);
        sg_zone_known = true;
    } else {
        free(bytes);
    }
}

/* When the clocks change in the year whose first day is `first`, days since 1970, as they show it before the change. */
static int64_t sg_zone_changes(const sg_zone_change* change, int64_t first, bool leap) {
    static const int16_t past[13] = { 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365 };
    int64_t month = first + past[change->month - 1] + (leap && change->month > 2);
    int64_t next = first + past[change->month] + (leap && change->month > 1);
    /* 1970-01-01 was a Thursday, and no moment here lies before the year 1. */
    int64_t day = month + (change->day + 7 - (month + 719163) % 7) % 7 + (change->week - 1) * 7;
    if (day >= next) day -= 7;
    return day * 86400 + change->seconds;
}
static int64_t sg_first_of_year(int64_t year) { return (year - 1) * 365 + (year - 1) / 4 - (year - 1) / 100 + (year - 1) / 400 - 719162; }
static int32_t sg_zone_by_rule(const sg_zone* zone, int64_t seconds) {
    if (!zone->changes) return zone->usual;
    int64_t days = seconds / 86400 - (seconds % 86400 < 0), year = 1970 + days * 400 / 146097;
    while (sg_first_of_year(year) > days) year--;
    while (sg_first_of_year(year + 1) <= days) year++;
    int64_t first = sg_first_of_year(year);
    bool leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    int64_t start = sg_zone_changes(&zone->starts, first, leap) - zone->usual, end = sg_zone_changes(&zone->ends, first, leap) - zone->summer;
    bool summer = start <= end ? seconds >= start && seconds < end : seconds >= start || seconds < end;
    return summer ? zone->summer : zone->usual;
}
static int32_t sg_zone_offset(const sg_zone* zone, int64_t seconds) {
    if (zone->count == 0 || seconds < sg_zone_moment(zone, 0)) return zone->before;
    if (seconds >= sg_zone_moment(zone, zone->count - 1)) return sg_zone_by_rule(zone, seconds);
    int64_t at = 0;
    for (int64_t left = zone->count - 1; left > 1; left -= left / 2) at += sg_zone_moment(zone, at + left / 2) <= seconds ? left / 2 : 0;
    return sg_zone_type(zone, at);
}
#endif
/* `System.offsetAt(seconds)`: the seconds the time zone of the system (`TZ`, `/etc/localtime`) is
   ahead of UTC then; 0 when the C library does not say. What `localtime_r` gives is the local date
   and time, counted as seconds since 1970 by the calendar of `std`, less `seconds`: `tm_gmtoff` is
   not POSIX. */
static int32_t sg_local_offset(int64_t seconds) {
#if SG_ZONE
    pthread_once(&sg_zone_once, sg_zone_begin);
    if (sg_zone_known) return sg_zone_offset(&sg_zone_read, seconds);
#endif
    time_t at = (time_t)seconds;
    struct tm local;
    if (!localtime_r(&at, &local)) return 0;
    int64_t month = local.tm_mon + 1, year = (int64_t)local.tm_year + 1900 - (month <= 2);
    int64_t era = (year >= 0 ? year : year - 399) / 400, of_era = year - era * 400;
    int64_t of_year = (153 * (month > 2 ? month - 3 : month + 9) + 2) / 5 + local.tm_mday - 1;
    int64_t days = era * 146097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719468;
    return (int32_t)(days * 86400 + local.tm_hour * 3600 + local.tm_min * 60 + local.tm_sec - seconds);
}
#endif
