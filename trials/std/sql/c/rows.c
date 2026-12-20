#include <sqlite3.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static long long now_ms(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (long long)t.tv_sec * 1000 + t.tv_nsec / 1000000;
}

/* The connection is opened without SQLite's own lock, as the driver of SG opens it, since one task uses a
   connection at a time; -DLOCKED opens it with the lock around every call. */
#ifdef LOCKED
#define FLAGS (SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX)
#else
#define FLAGS (SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_NOMUTEX)
#endif

int main(int argc, char **argv) {
    long long count = argc > 1 ? atoll(argv[1]) : 1000000;
    sqlite3 *db;
    if (sqlite3_open_v2(":memory:", &db, FLAGS, NULL) != SQLITE_OK) return 1;
    if (sqlite3_exec(db, "create table t (id integer primary key, word text, n integer)", NULL, NULL, NULL) != SQLITE_OK) return 1;
    long long start = now_ms();
    sqlite3_exec(db, "begin", NULL, NULL, NULL);
    sqlite3_stmt *insert;
    if (sqlite3_prepare_v2(db, "insert into t (word, n) values (?, ?)", -1, &insert, NULL) != SQLITE_OK) return 1;
    for (long long i = 0; i < count; i++) {
        char word[32];
        int length = snprintf(word, sizeof word, "word %lld", i);
        sqlite3_bind_text(insert, 1, word, length, SQLITE_TRANSIENT);
        sqlite3_bind_int64(insert, 2, i);
        if (sqlite3_step(insert) != SQLITE_DONE) return 1;
        sqlite3_reset(insert);
    }
    sqlite3_finalize(insert);
    sqlite3_exec(db, "commit", NULL, NULL, NULL);
    long long inserted = now_ms() - start;
    start = now_ms();
    sqlite3_stmt *select;
    if (sqlite3_prepare_v2(db, "select word, n from t", -1, &select, NULL) != SQLITE_OK) return 1;
    long long sum = 0, bytes = 0;
    while (sqlite3_step(select) == SQLITE_ROW) {
        /* The text is copied, as a program that keeps it does. */
        int length = sqlite3_column_bytes(select, 0);
        char *copy = malloc((size_t)length + 1);
        memcpy(copy, sqlite3_column_text(select, 0), (size_t)length);
        bytes += length;
        free(copy);
        sum += sqlite3_column_int64(select, 1);
    }
    sqlite3_finalize(select);
    printf("%lld %lld\ninsert %lld ms, read %lld ms\n", sum, bytes, inserted, now_ms() - start);
    sqlite3_close(db);
    return 0;
}
