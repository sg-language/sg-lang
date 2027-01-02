// `sql` in Go: SQLite through `database/sql` and `mattn/go-sqlite3` (choice 4503), linked with the SQLite the other two
// have (`-tags libsqlite3`). See ../sg/main.sg for what each command does and prints. A command that runs many times is
// prepared once, as the documentation of `database/sql` asks for.
package main

import (
	"database/sql"
	"fmt"
	"os"
	"strconv"
	"time"
	"uuid"

	_ "github.com/mattn/go-sqlite3"
)

const usage = "usage: sql library | insert OUT USERS | users DB TIMES | insert-wide OUT ROWS | wide DB TIMES | insert-posts OUT USERS ARTICLES COMMENTS plain|other | posts DB USERS TIMES | insert-tree OUT USERS ARTICLES COMMENTS | tree DB TIMES | typed DB TIMES | statements DB COUNT TIMES | blobs DB TIMES | held DB CONNECTIONS | together DB TASKS | beside DB TASKS TIMES TRANSACTIONS"

// 2023-10-01T10:00:00Z and 2025-08-17T00:00:00Z, where the moments of the rows begin.
const (
	start      = 1696154400000
	postsStart = 1755388800000
	wideStart  = 1700000000000
)

const (
	plainText = "text text text text text text text text text text text text"
	otherText = "Dün akşam yağmur vardı, 東京は晴れ, а в Москве снег 🙂 çok şükür"
)

// How many users one transaction of `beside` puts in.
const together = 10

const (
	insertUser    = "insert into users (id, created, email, active) values (?, ?, ?, ?)"
	insertArticle = "insert into articles (id, created, userId, text) values (?, ?, ?, ?)"
	insertComment = "insert into comments (id, created, articleId, text) values (?, ?, ?, ?)"
	selectUsers   = "select id, created, email, active from users order by id"
	columns       = "users.id, users.created, users.email, users.active, articles.id, articles.created, articles.userId, articles.text, comments.id, comments.created, comments.articleId, comments.text"
	join          = "from users left join articles on articles.userId = users.id left join comments on comments.articleId = articles.id"
	order         = "order by users.created, articles.created, comments.created"
)

type user struct {
	id      int64
	created time.Time
	email   string
	active  bool
}

type article struct {
	id      int64
	created time.Time
	user    int64
	text    string
}

type comment struct {
	id      int64
	created time.Time
	article int64
	text    string
}

// The user `id`, counted from 1, made a minute after the one before it.
func userOf(id int64) user {
	return user{id, time.UnixMilli(start + (id-1)*60000), emailOf(id), true}
}

func emailOf(id int64) string {
	return fmt.Sprintf("user%08d@example.com", id)
}

func secondsOf(moment time.Time) int64 {
	return (moment.UnixMilli() - start) / 1000
}

// What was read, added up.
type seen struct {
	rows, ids, seconds, bytes, active int64
}

func (s *seen) user(u *user) {
	s.rows++
	s.ids += u.id
	s.seconds += secondsOf(u.created)
	s.bytes += int64(len(u.email))
	if u.active {
		s.active++
	}
}

func (s *seen) add(other seen) {
	s.rows += other.rows
	s.ids += other.ids
	s.seconds += other.seconds
	s.bytes += other.bytes
	s.active += other.active
}

func (s *seen) show() {
	fmt.Printf("rows %d\nids %d\nseconds %d\nbytes %d\nactive %d\n", s.rows, s.ids, s.seconds, s.bytes, s.active)
}

// ---- the file

// A database whose connections hold their foreign keys, wait a minute for a lock and do not wait for the disk.
// `database/sql` gives a connection to one goroutine at a time, so SQLite need not lock it, as the other two do not; and
// the statements of `Query` are kept, as many as SG's driver keeps, which the package leaves to be asked for.
func open(path string) (*sql.DB, error) {
	return sql.Open("sqlite3", "file:"+path+"?_foreign_keys=1&_synchronous=off&_busy_timeout=60000&_mutex=no&_stmt_cache_size=256")
}

func create(path string) (*sql.DB, error) {
	db, err := open(path)
	if err != nil {
		return nil, err
	}
	for _, text := range []string{
		"create table users (id integer primary key not null, created integer not null, email text not null, active integer not null)",
		"create index users_created on users(created)",
		"create table articles (id integer primary key not null, created integer not null, userId integer not null references users(id), text text not null)",
		"create index articles_created on articles(created)",
		"create index articles_userId on articles(userId)",
		"create table comments (id integer primary key not null, created integer not null, articleId integer not null references articles(id), text text not null)",
		"create index comments_created on comments(created)",
		"create index comments_articleId on comments(articleId)",
	} {
		if _, err := db.Exec(text); err != nil {
			db.Close()
			return nil, err
		}
	}
	return db, nil
}

func library() error {
	db, err := sql.Open("sqlite3", ":memory:")
	if err != nil {
		return err
	}
	defer db.Close()
	var version string
	if err := db.QueryRow("select sqlite_version() || ' ' || sqlite_source_id()").Scan(&version); err != nil {
		return err
	}
	fmt.Println(version)
	rows, err := db.Query("pragma compile_options")
	if err != nil {
		return err
	}
	defer rows.Close()
	for rows.Next() {
		var option string
		if err := rows.Scan(&option); err != nil {
			return err
		}
		fmt.Println(option)
	}
	return rows.Err()
}

// Runs `work` in a transaction, which is rolled back when it fails.
func inTransaction(db *sql.DB, work func(tx *sql.Tx) error) error {
	tx, err := db.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()
	if err := work(tx); err != nil {
		return err
	}
	return tx.Commit()
}

// ---- users

func addUser(stmt *sql.Stmt, u user) error {
	_, err := stmt.Exec(u.id, u.created.UnixMilli(), u.email, u.active)
	return err
}

func addArticle(stmt *sql.Stmt, a article) error {
	_, err := stmt.Exec(a.id, a.created.UnixMilli(), a.user, a.text)
	return err
}

func addComment(stmt *sql.Stmt, c comment) error {
	_, err := stmt.Exec(c.id, c.created.UnixMilli(), c.article, c.text)
	return err
}

func insert(path string, users int64) error {
	db, err := create(path)
	if err != nil {
		return err
	}
	defer db.Close()
	err = inTransaction(db, func(tx *sql.Tx) error {
		stmt, err := tx.Prepare(insertUser)
		if err != nil {
			return err
		}
		defer stmt.Close()
		for id := int64(1); id <= users; id++ {
			if err := addUser(stmt, userOf(id)); err != nil {
				return err
			}
		}
		return nil
	})
	if err != nil {
		return err
	}
	fmt.Printf("rows %d\n", users)
	return nil
}

// The user of a row of `id`, `created`, `email` and `active`.
func scanUser(rows *sql.Rows, u *user) error {
	var created int64
	if err := rows.Scan(&u.id, &created, &u.email, &u.active); err != nil {
		return err
	}
	u.created = time.UnixMilli(created)
	return nil
}

func allUsers(stmt *sql.Stmt) ([]user, error) {
	rows, err := stmt.Query()
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var users []user
	for rows.Next() {
		var u user
		if err := scanUser(rows, &u); err != nil {
			return nil, err
		}
		users = append(users, u)
	}
	return users, rows.Err()
}

func readUsers(path string, times int64) (seen, error) {
	var s seen
	db, err := open(path)
	if err != nil {
		return s, err
	}
	defer db.Close()
	stmt, err := db.Prepare(selectUsers)
	if err != nil {
		return s, err
	}
	defer stmt.Close()
	for range times {
		users, err := allUsers(stmt)
		if err != nil {
			return s, err
		}
		for i := range users {
			s.user(&users[i])
		}
	}
	return s, nil
}

// ---- rows of many kinds

const insertEntry = "insert into entries (id, account, name, note, price, rate, paid, photo, created, shipped, day, token) values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"

func isNull(drawn int64, column int) bool {
	return drawn>>column&1 == 1
}

// The values of the entry `id`, counted from 1: a number that looks drawn says what it holds, and its bits which
// columns are null. SQLite has no kind for a day or an id, so they go as their text.
func entryOf(id int64) []any {
	drawn := (id - 1) * 2654435761 % 4294967296
	photo := make([]byte, 64)
	for k := range photo {
		photo[k] = byte(drawn + int64(k)*31)
	}
	var token uuid.UUID
	for k := range token {
		token[k] = byte(drawn>>(8*(k%4))) ^ byte(k*17)
	}
	token[6] = token[6]&0x0F | 0x40
	token[8] = token[8]&0x3F | 0x80
	created := time.UnixMilli(wideStart + drawn).UTC()
	epoch := time.Unix(0, 0).UTC()
	values := []any{
		id, drawn*1000 + 7, fmt.Sprintf("Customer %d", id),
		fmt.Sprintf("Çağrı %d: ödeme bekliyor, 注文 %d", id, drawn%1000),
		float64(drawn%1000000) / 100, float64(drawn%997) / 997, drawn%3 == 0, photo,
		created, created.Add(time.Duration(drawn%30) * 24 * time.Hour),
		epoch.AddDate(0, 0, int(19000+drawn%3000)).Format(time.DateOnly), token.String(),
	}
	for column := 4; column <= 12; column++ {
		if isNull(drawn, column) {
			values[column-1] = nil
		}
	}
	return values
}

func insertWide(path string, count int64) error {
	db, err := open(path)
	if err != nil {
		return err
	}
	defer db.Close()
	_, err = db.Exec("create table entries (id integer primary key not null, account integer not null, name text not null, note text, price real, rate real, paid boolean, photo blob, created datetime, shipped datetime, day date, token text)")
	if err != nil {
		return err
	}
	err = inTransaction(db, func(tx *sql.Tx) error {
		stmt, err := tx.Prepare(insertEntry)
		if err != nil {
			return err
		}
		defer stmt.Close()
		for id := int64(1); id <= count; id++ {
			if _, err := stmt.Exec(entryOf(id)...); err != nil {
				return err
			}
		}
		return nil
	})
	if err != nil {
		return err
	}
	fmt.Printf("rows %d\n", count)
	return nil
}

func wide(path string, times int64) error {
	db, err := open(path)
	if err != nil {
		return err
	}
	defer db.Close()
	stmt, err := db.Prepare("select id, account, name, note, price, rate, paid, photo, created, shipped, day, token from entries order by id")
	if err != nil {
		return err
	}
	defer stmt.Close()
	var count, nulls, ids, accounts, texts, cents, parts, paidOnes, photos, createds, shippeds, days, tokens int64
	one := func() error {
		rows, err := stmt.Query()
		if err != nil {
			return err
		}
		defer rows.Close()
		for rows.Next() {
			var id, account int64
			var name string
			var note, token sql.NullString
			var price, rate sql.NullFloat64
			var paid sql.NullBool
			var photo []byte
			var created, shipped, day sql.NullTime
			if err := rows.Scan(&id, &account, &name, &note, &price, &rate, &paid, &photo, &created, &shipped, &day, &token); err != nil {
				return err
			}
			count++
			ids += id
			accounts += account
			texts += int64(len(name))
			if note.Valid {
				texts += int64(len(note.String))
			} else {
				nulls++
			}
			if price.Valid {
				cents += int64(price.Float64*100 + 0.5)
			} else {
				nulls++
			}
			if rate.Valid {
				parts += int64(rate.Float64*997 + 0.5)
			} else {
				nulls++
			}
			if !paid.Valid {
				nulls++
			} else if paid.Bool {
				paidOnes++
			}
			if photo != nil {
				photos += int64(len(photo)) + int64(photo[0]) + int64(photo[len(photo)-1])
			} else {
				nulls++
			}
			if created.Valid {
				createds += created.Time.UnixMilli() - wideStart
			} else {
				nulls++
			}
			if shipped.Valid {
				shippeds += shipped.Time.UnixMilli() - wideStart
			} else {
				nulls++
			}
			if day.Valid {
				days += day.Time.Unix() / 86400
			} else {
				nulls++
			}
			if token.Valid {
				id, err := uuid.Parse(token.String)
				if err != nil {
					return err
				}
				tokens += int64(id[0]) + int64(id[15])
			} else {
				nulls++
			}
		}
		return rows.Err()
	}
	for range times {
		if err := one(); err != nil {
			return err
		}
	}
	fmt.Printf("rows %d\nnulls %d\nids %d\naccounts %d\ntexts %d\ncents %d\nparts %d\npaid %d\nphotos %d\ncreated %d\nshipped %d\ndays %d\ntokens %d\n",
		count, nulls, ids, accounts, texts, cents, parts, paidOnes, photos, createds, shippeds, days, tokens)
	return nil
}

// ---- users with their articles and comments

func insertPosts(path string, users, articles, comments int64, text string) error {
	db, err := create(path)
	if err != nil {
		return err
	}
	defer db.Close()
	var prepared [3]*sql.Stmt
	for i, text := range []string{insertUser, insertArticle, insertComment} {
		if prepared[i], err = db.Prepare(text); err != nil {
			return err
		}
		defer prepared[i].Close()
	}
	var made, articleID, commentID int64
	// The moment of the next row, a second after the one before it.
	next := func() time.Time {
		at := time.UnixMilli(postsStart + made*1000)
		made++
		return at
	}
	for id := int64(1); id <= users; id++ {
		err := inTransaction(db, func(tx *sql.Tx) error {
			ofUsers, ofArticles, ofComments := tx.Stmt(prepared[0]), tx.Stmt(prepared[1]), tx.Stmt(prepared[2])
			if err := addUser(ofUsers, user{id, next(), emailOf(id), true}); err != nil {
				return err
			}
			for range articles {
				articleID++
				if err := addArticle(ofArticles, article{articleID, next(), id, text}); err != nil {
					return err
				}
				for range comments {
					commentID++
					if err := addComment(ofComments, comment{commentID, next(), articleID, text}); err != nil {
						return err
					}
				}
			}
			return nil
		})
		if err != nil {
			return err
		}
	}
	fmt.Printf("rows %d\n", made)
	return nil
}

func minuteOf(id int64) time.Time {
	return time.UnixMilli(start + id*60000)
}

func insertTree(path string, users, articles, comments int64) error {
	db, err := create(path)
	if err != nil {
		return err
	}
	defer db.Close()
	// `count` rows of one kind in one transaction.
	kind := func(text string, count int64, add func(stmt *sql.Stmt, id int64) error) error {
		return inTransaction(db, func(tx *sql.Tx) error {
			stmt, err := tx.Prepare(text)
			if err != nil {
				return err
			}
			defer stmt.Close()
			for id := int64(1); id <= count; id++ {
				if err := add(stmt, id); err != nil {
					return err
				}
			}
			return nil
		})
	}
	err = kind(insertUser, users, func(stmt *sql.Stmt, id int64) error {
		return addUser(stmt, user{id, minuteOf(id), emailOf(id), id%2 == 0})
	})
	if err != nil {
		return err
	}
	err = kind(insertArticle, users*articles, func(stmt *sql.Stmt, id int64) error {
		return addArticle(stmt, article{id, minuteOf(id), (id-1)/articles + 1, "article text"})
	})
	if err != nil {
		return err
	}
	err = kind(insertComment, users*articles*comments, func(stmt *sql.Stmt, id int64) error {
		return addComment(stmt, comment{id, minuteOf(id), (id-1)/comments + 1, "comment text"})
	})
	if err != nil {
		return err
	}
	fmt.Printf("rows %d\n", users+users*articles+users*articles*comments)
	return nil
}

// Users, articles and comments, each in the order they came.
type tree struct {
	users    []user
	articles []article
	comments []comment
}

// The rows of a join, each a comment beside its article and its user, taken apart. They come in the order of their
// users and articles, so a new one is one that is not the last.
func (t *tree) joined(stmt *sql.Stmt, values ...any) error {
	rows, err := stmt.Query(values...)
	if err != nil {
		return err
	}
	defer rows.Close()
	var lastUser, lastArticle int64
	for rows.Next() {
		var u user
		var a article
		var c comment
		var ofUser, ofArticle, ofComment int64
		err := rows.Scan(&u.id, &ofUser, &u.email, &u.active, &a.id, &ofArticle, &a.user, &a.text, &c.id, &ofComment, &c.article, &c.text)
		if err != nil {
			return err
		}
		u.created, a.created, c.created = time.UnixMilli(ofUser), time.UnixMilli(ofArticle), time.UnixMilli(ofComment)
		if u.id != lastUser {
			lastUser = u.id
			t.users = append(t.users, u)
		}
		if a.id != lastArticle {
			lastArticle = a.id
			t.articles = append(t.articles, a)
		}
		t.comments = append(t.comments, c)
	}
	return rows.Err()
}

// What of a tree is printed.
type grown struct {
	users, articles, comments, ids, seconds, bytes int64
}

func (g *grown) tree(t *tree) {
	g.users += int64(len(t.users))
	g.articles += int64(len(t.articles))
	g.comments += int64(len(t.comments))
	for i := range t.users {
		u := &t.users[i]
		g.ids += u.id
		g.seconds += secondsOf(u.created)
		g.bytes += int64(len(u.email))
	}
	for i := range t.articles {
		a := &t.articles[i]
		g.ids += a.id + a.user
		g.seconds += secondsOf(a.created)
		g.bytes += int64(len(a.text))
	}
	for i := range t.comments {
		c := &t.comments[i]
		g.ids += c.id + c.article
		g.seconds += secondsOf(c.created)
		g.bytes += int64(len(c.text))
	}
}

func (g *grown) show() {
	fmt.Printf("users %d\narticles %d\ncomments %d\nids %d\nseconds %d\nbytes %d\n", g.users, g.articles, g.comments, g.ids, g.seconds, g.bytes)
}

func posts(path string, users, times int64) error {
	db, err := open(path)
	if err != nil {
		return err
	}
	defer db.Close()
	stmt, err := db.Prepare("select " + columns + " " + join + " where users.email = ? " + order)
	if err != nil {
		return err
	}
	defer stmt.Close()
	var g grown
	for range times {
		var t tree
		for id := int64(1); id <= users; id++ {
			if err := t.joined(stmt, emailOf(id)); err != nil {
				return err
			}
		}
		g.tree(&t)
	}
	g.show()
	return nil
}

func readTree(path string, times int64) error {
	db, err := open(path)
	if err != nil {
		return err
	}
	defer db.Close()
	stmt, err := db.Prepare("select " + columns + " " + join + " " + order)
	if err != nil {
		return err
	}
	defer stmt.Close()
	var g grown
	for range times {
		var t tree
		if err := t.joined(stmt); err != nil {
			return err
		}
		g.tree(&t)
	}
	g.show()
	return nil
}

// A row of the join as one struct.
type line struct {
	userID, userCreated                         int64
	userEmail                                   string
	userActive                                  bool
	articleID, articleCreated, articleUserID    int64
	articleText                                 string
	commentID, commentCreated, commentArticleID int64
	commentText                                 string
}

func allLines(stmt *sql.Stmt) ([]line, error) {
	rows, err := stmt.Query()
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var lines []line
	for rows.Next() {
		var l line
		err := rows.Scan(&l.userID, &l.userCreated, &l.userEmail, &l.userActive, &l.articleID, &l.articleCreated, &l.articleUserID, &l.articleText,
			&l.commentID, &l.commentCreated, &l.commentArticleID, &l.commentText)
		if err != nil {
			return nil, err
		}
		lines = append(lines, l)
	}
	return lines, rows.Err()
}

func typed(path string, times int64) error {
	db, err := open(path)
	if err != nil {
		return err
	}
	defer db.Close()
	stmt, err := db.Prepare("select " + columns + " " + join + " " + order)
	if err != nil {
		return err
	}
	defer stmt.Close()
	var s seen
	for range times {
		lines, err := allLines(stmt)
		if err != nil {
			return err
		}
		for i := range lines {
			l := &lines[i]
			s.rows++
			s.ids += l.userID + l.articleID + l.articleUserID + l.commentID + l.commentArticleID
			s.seconds += (l.userCreated + l.articleCreated + l.commentCreated - 3*start) / 1000
			s.bytes += int64(len(l.userEmail) + len(l.articleText) + len(l.commentText))
			if l.userActive {
				s.active++
			}
		}
	}
	s.show()
	return nil
}

// ---- texts that differ

func statements(path string, count, times int64) error {
	db, err := open(path)
	if err != nil {
		return err
	}
	defer db.Close()
	var users int64
	if err := db.QueryRow("select count(*) from users").Scan(&users); err != nil {
		return err
	}
	// A program that writes a number into its text, as many do, has a text for each number.
	texts := make([]string, count)
	for n := range texts {
		texts[n] = "select id, created, email, active from users where id = ? limit " + strconv.Itoa(n+1)
	}
	var s seen
	one := func(text string, id int64) error {
		rows, err := db.Query(text, id)
		if err != nil {
			return err
		}
		defer rows.Close()
		for rows.Next() {
			var u user
			if err := scanUser(rows, &u); err != nil {
				return err
			}
			s.user(&u)
		}
		return rows.Err()
	}
	for range times {
		for n, text := range texts {
			if err := one(text, int64(n)%users+1); err != nil {
				return err
			}
		}
	}
	s.show()
	return nil
}

// ---- large bytes

func blobs(path string, times int64) error {
	db, err := open(path)
	if err != nil {
		return err
	}
	defer db.Close()
	stmt, err := db.Prepare("select id, data from files order by id")
	if err != nil {
		return err
	}
	defer stmt.Close()
	var count, bytes, sum int64
	one := func() error {
		rows, err := stmt.Query()
		if err != nil {
			return err
		}
		defer rows.Close()
		for rows.Next() {
			var id int64
			// The bytes of the row, lent until the next one.
			var data sql.RawBytes
			if err := rows.Scan(&id, &data); err != nil {
				return err
			}
			count++
			bytes += int64(len(data))
			sum += int64(data[0]) + int64(data[len(data)/2]) + int64(data[len(data)-1])
		}
		return rows.Err()
	}
	for range times {
		if err := one(); err != nil {
			return err
		}
	}
	fmt.Printf("rows %d\nbytes %d\nsum %d\n", count, bytes, sum)
	return nil
}

func held(path string, connections int64) error {
	var kept []*sql.DB
	var bytes int64
	for range connections {
		db, err := open(path)
		if err != nil {
			return err
		}
		defer db.Close()
		var data []byte
		if err := db.QueryRow("select data from files where id = 1").Scan(&data); err != nil {
			return err
		}
		bytes += int64(len(data))
		kept = append(kept, db)
	}
	fmt.Printf("connections %d\nbytes %d\n", len(kept), bytes)
	return nil
}

// ---- many at once

// Runs each of `works` in a goroutine and adds up what they saw, or gives the first error.
func each(works []func() (seen, error)) (seen, error) {
	type answer struct {
		seen seen
		err  error
	}
	answers := make(chan answer)
	for _, work := range works {
		go func() {
			s, err := work()
			answers <- answer{s, err}
		}()
	}
	var all seen
	var first error
	for range works {
		one := <-answers
		all.add(one.seen)
		if first == nil {
			first = one.err
		}
	}
	return all, first
}

func readTogether(path string, tasks int64) error {
	works := make([]func() (seen, error), tasks)
	for i := range works {
		works[i] = func() (seen, error) { return readUsers(path, 1) }
	}
	all, err := each(works)
	if err != nil {
		return err
	}
	all.show()
	return nil
}

// All users read `times` times, those that were there before the writer began added up. Each reading sees the file as
// it was at one moment: a whole number of transactions, and no fewer than the reading before it.
func readsBeside(path string, there, times int64) (seen, error) {
	var s seen
	db, err := open(path)
	if err != nil {
		return s, err
	}
	defer db.Close()
	stmt, err := db.Prepare(selectUsers)
	if err != nil {
		return s, err
	}
	defer stmt.Close()
	var before int64
	one := func() error {
		rows, err := stmt.Query()
		if err != nil {
			return err
		}
		defer rows.Close()
		var later int64
		for rows.Next() {
			var u user
			if err := scanUser(rows, &u); err != nil {
				return err
			}
			if u.id > there {
				later++
			} else {
				s.user(&u)
			}
		}
		if later%together != 0 || later < before {
			return fmt.Errorf("%d users of the writer were seen after %d, which is no moment of the file", later, before)
		}
		before = later
		return rows.Err()
	}
	for range times {
		if err := one(); err != nil {
			return s, err
		}
	}
	return s, nil
}

func writesBeside(path string, there, transactions int64) (seen, error) {
	db, err := open(path)
	if err != nil {
		return seen{}, err
	}
	defer db.Close()
	stmt, err := db.Prepare(insertUser)
	if err != nil {
		return seen{}, err
	}
	defer stmt.Close()
	id := there
	for range transactions {
		err := inTransaction(db, func(tx *sql.Tx) error {
			inside := tx.Stmt(stmt)
			for range together {
				id++
				if err := addUser(inside, userOf(id)); err != nil {
					return err
				}
			}
			return nil
		})
		if err != nil {
			return seen{}, err
		}
	}
	return seen{}, nil
}

func beside(path string, tasks, times, transactions int64) error {
	db, err := open(path)
	if err != nil {
		return err
	}
	defer db.Close()
	var there, after int64
	if err := db.QueryRow("select count(*) from users").Scan(&there); err != nil {
		return err
	}
	works := []func() (seen, error){func() (seen, error) { return writesBeside(path, there, transactions) }}
	for range tasks {
		works = append(works, func() (seen, error) { return readsBeside(path, there, times) })
	}
	all, err := each(works)
	if err != nil {
		return err
	}
	if err := db.QueryRow("select count(*) from users").Scan(&after); err != nil {
		return err
	}
	all.show()
	fmt.Printf("written %d\n", after-there)
	return nil
}

// ---- the command line

func wrong() {
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}

func main() {
	args := os.Args[1:]
	number := func(at int, most int64) int64 {
		value, err := strconv.ParseInt(args[at], 10, 64)
		if err != nil || value < 1 || value > most {
			wrong()
		}
		return value
	}
	const many, few = 1000000000, 1000000
	var err error
	command := ""
	if len(args) > 0 {
		command = args[0]
	}
	switch {
	case command == "library" && len(args) == 1:
		err = library()
	case command == "insert" && len(args) == 3:
		err = insert(args[1], number(2, many))
	case command == "users" && len(args) == 3:
		var s seen
		if s, err = readUsers(args[1], number(2, many)); err == nil {
			s.show()
		}
	case command == "insert-wide" && len(args) == 3:
		err = insertWide(args[1], number(2, many))
	case command == "wide" && len(args) == 3:
		err = wide(args[1], number(2, many))
	case command == "insert-posts" && len(args) == 6 && (args[5] == "plain" || args[5] == "other"):
		text := plainText
		if args[5] == "other" {
			text = otherText
		}
		err = insertPosts(args[1], number(2, few), number(3, few), number(4, few), text)
	case command == "posts" && len(args) == 4:
		err = posts(args[1], number(2, few), number(3, many))
	case command == "insert-tree" && len(args) == 5:
		err = insertTree(args[1], number(2, few), number(3, few), number(4, few))
	case command == "tree" && len(args) == 3:
		err = readTree(args[1], number(2, many))
	case command == "typed" && len(args) == 3:
		err = typed(args[1], number(2, many))
	case command == "statements" && len(args) == 4:
		err = statements(args[1], number(2, few), number(3, many))
	case command == "blobs" && len(args) == 3:
		err = blobs(args[1], number(2, many))
	case command == "held" && len(args) == 3:
		err = held(args[1], number(2, 1000))
	case command == "together" && len(args) == 3:
		err = readTogether(args[1], number(2, 1000))
	case command == "beside" && len(args) == 5:
		err = beside(args[1], number(2, 1000), number(3, many), number(4, many))
	default:
		wrong()
	}
	if err != nil {
		fmt.Fprintf(os.Stderr, "sql: %v\n", err)
		os.Exit(1)
	}
}
