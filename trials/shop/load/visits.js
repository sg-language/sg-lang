// What the customers of the shop do, for k6 (choice 4522): `load.py` writes the plan, starts k6 on this file and reads what it tells.
// README.md says what each visit is for. A visit is drawn from the seed and its own number, so every server is sent the same visits in the
// same order, whichever virtual user carries one out; its requests follow each other, as those of one person do.
import http from 'k6/http'
import crypto from 'k6/crypto'
import exec from 'k6/execution'
import { sleep } from 'k6'
import { Counter, Gauge, Trend } from 'k6/metrics'

const plan = JSON.parse(open(__ENV.PLAN))
const secret = new Uint8Array(plan.secret.match(/../g).map(pair => parseInt(pair, 16))).buffer
const KINDS = (plan.visits ?? []).map(([kind]) => kind)
const picture = KINDS.includes('catalog') ? open(plan.picture, 'b') : null

// An answer that is not what it must be; one that did not come in time or was 503; and those that came within `plan.intime`.
const wrong = new Counter('wrong'), unserved = new Counter('unserved'), intime = new Counter('intime')
// How long after its moment a visit began, how long a first request took with its connection, and until when a buyer in the sale knew.
const late = new Trend('late', true), opened = new Trend('opened', true), told = new Trend('told', true)
// When the load began, by the clock: k6 is busy before that with itself.
const began = new Gauge('began')
const placed = new Counter('placed'), paid = new Counter('paid'), soldout = new Counter('soldout'), again = new Counter('again')
// Where something goes wrong with the shop (`trouble.py`): the requests that were asked to panic and did, and the payments whose customer gave up
// before anybody knew whether the card was charged.
const panicked = new Counter('panicked'), unclear = new Counter('unclear')
// And the customers who gave up on an order they heard nothing of: it may be there.
const gaveUp = new Counter('gave_up')
// And the pictures that were 500 `broken` where the program may open no file more (`plan.broken`): not served, and not wrong.
const broken = new Counter('broken')
const FILES = ['GET /products/{id}/image', 'PUT /products/{id}/image']
// There a customer presses again for so many seconds when an order or a payment is not answered.
const patient = plan.patience !== undefined

export const options = {
    ...plan.options, scenarios: plan.scenarios, thresholds: plan.thresholds, insecureSkipTLSVerify: true, discardResponseBodies: true,
    systemTags: ['name', 'status', 'scenario'], summaryTrendStats: ['count', 'med', 'p(95)', 'p(99)', 'p(99.9)', 'max'], noUsageReport: true,
}

const OVER = {}
// How long a customer waits for an answer.
const TIMEOUT = plan.timeout ?? '10s'
let complaints = 0, untold = 0
// The minute of the load in which the visit was due.
let minute = '0'
// What a visit draws its panics from, where some requests are asked to panic; none of its other draws change by it.
let fate = null

function complain(why) {
    wrong.add(1)
    if (++complaints <= 3) console.error(why)
}

function ask(name, method, path, want, more = {}) {
    const headers = more.headers ?? {}
    let body = null
    if (more.body !== undefined) {
        body = more.type ? more.body : JSON.stringify(more.body)
        headers['content-type'] = more.type ?? 'application/json'
    }
    if (fate && name !== REFUSED && !more.calm && panics(name)) {
        // The same request, asked to panic: that is 500 and ends this request alone, so the customer asks again and is answered as ever.
        const fell = http.request(method, plan.base + path, body, { headers: { ...headers, 'x-trial': 'panic' }, tags: { name: 'panic', part: 'panic', minute }, timeout: TIMEOUT })
        if (fell.status === 500) panicked.add(1)
        else if (!lost(fell)) {
            complain(`${method} ${path}, asked to panic: ${fell.status}, not 500: ${String(fell.body).slice(0, 300)}`)
            throw OVER
        }
    }
    // Where a picture may be `broken`, its answer is read, to tell that from any other 500.
    const got = http.request(method, plan.base + path, body, { headers, tags: { name, part: more.part ?? 'rest', minute }, responseType: more.bytes && !plan.broken ? 'none' : 'text', timeout: TIMEOUT })
    const nowhere = plan.broken && got.status === 500 && FILES.includes(name) && String(got.body).startsWith('{"error":"broken"}')
    if (nowhere) broken.add(1)
    if (nowhere || lost(got) && !(more.leaving && got.status === 503)) {
        unserved.add(1)
        // The first of them are told, with what k6 has to say of each.
        if (plan.told && ++untold <= plan.told) console.error(`not served: ${method} ${path}: ${got.status} over ${got.proto}, ${got.error_code} ${got.error}`)
        if (more.again) return null
        throw OVER
    }
    const good = (Array.isArray(want) ? want.includes(got.status) : got.status === want) && got.proto === plan.proto && (more.begins === undefined || [].concat(more.begins).some(one => got.body.startsWith(one)))
    if (!good) {
        complain(`${method} ${path}: ${got.status} over ${got.proto}, not ${want}: ${String(got.body).slice(0, 300)}`)
        throw OVER
    }
    if (got.timings.duration <= plan.intime) intime.add(1)
    return got
}

// No answer, or 503. Where something goes wrong with the shop, an answer that broke off on its way is no answer either: the program was ended in the middle of it.
function lost(got) {
    return got.status === 0 || got.status === 503 || patient && got.error_code > 0 && (got.error_code < 1400 || got.error_code >= 1600)
}

// Whether this request is asked to panic: `plan.panics` is the share of all requests and that of the orders, from `plan.window[0]` to
// `plan.window[1]` milliseconds of the load.
function panics(name) {
    const since = Date.now() - exec.scenario.startTime
    return since >= plan.window[0] && since < plan.window[1] && fate.next() < plan.panics[name === 'POST /orders' ? 1 : 0]
}

// ---- what a visit draws

function draws(number) {
    let state = (plan.seed * 2654435761 + number * 40503 + 1) >>> 0
    const next = () => {
        state = state + 0x6D2B79F5 >>> 0
        let t = Math.imul(state ^ state >>> 15, state | 1)
        t ^= t + Math.imul(t ^ t >>> 7, t | 61)
        return ((t ^ t >>> 14) >>> 0) / 4294967296
    }
    const below = n => Math.floor(next() * n)
    return {
        number, next, below, one: list => list[below(list.length)],
        weighed: pairs => {
            let at = next()
            for (const [what, weight] of pairs) if ((at -= weight) < 0) return what
            return pairs[pairs.length - 1][0]
        },
        // A few products are asked for far more often than the rest: one in five requests is for one of the first hundredth. Each twentieth is not sold any more.
        product: () => { const n = 1 + Math.floor(plan.products * next() ** 3); return n % 20 ? n : n - 1 },
    }
}

// Each visit of a customer is another customer's, round and round, so that two visits of one never meet.
const customer = d => plan.customers[0] + d.number % plan.customers[1]

function signed(whose, role = 'customer', session = '0'.repeat(32)) {
    const said = `${session}.${whose}.${role}.${Math.floor(Date.now() / 1000) + 1800}`
    http.cookieJar().set(plan.base, 'shop', `${said}.${crypto.hmac('sha256', secret, said, 'base64rawurl')}`)
}

// ---- the requests most visits are made of

function browse(d) {
    if (d.next() < 0.27) return ask('GET /products/search', 'GET', `/products/search?q=${d.one(plan.words)}%20${d.one(plan.words)}`, 200, { begins: '{"products":[' })
    let query = `page=${d.next() < 0.7 ? 0 : d.below(5)}`
    if (d.next() < 0.7) query += `&category=${d.one(plan.categories)}`
    if (d.next() < 0.2) query += `&min=${1000 * d.below(10)}&max=${20000 + 1000 * d.below(30)}`
    if (d.next() < 0.5) query += `&sort=${d.one(['price', '-price', 'name'])}`
    return ask('GET /products', 'GET', `/products?${query}`, 200, { begins: '{"total":' })
}

function product(d, id = d.product()) {
    if (d.next() < 0.2) return ask('GET /products/{id}/stock', 'GET', `/products/${id}/stock`, 200, { begins: `{"product":${id},` })
    return ask('GET /products/{id}', 'GET', `/products/${id}`, 200, { begins: `{"id":${id},` })
}

// One in three has the picture already and asks whether it is still the same.
function image(d) {
    const id = d.product(), tag = `"${plan.pictures[id % plan.pictures.length]}"`, has = d.next() < 1 / 3
    const got = ask('GET /products/{id}/image', 'GET', `/products/${id}/image`, has ? 304 : 200, { bytes: true, headers: has ? { 'if-none-match': tag } : {} })
    if (got.headers.Etag !== tag) complain(`the image of ${id}: ${got.headers.Etag}, not ${tag}`)
}

const add = (id, count) => ask('POST /cart/items', 'POST', '/cart/items', 200, { body: { product: id, count }, begins: `{"product":${id},` })
const cart = () => ask('GET /cart', 'GET', '/cart', 200, { begins: '{"items":[' }).json('total')

// What a customer does who hears nothing of an order: the same again, with the same key, about once a second for as long as `plan.patience`. Without
// it, as ever: the visit ends with the first request that is not served.
function pressed(d, press) {
    if (!patient) return press(1)
    const until = Date.now() + 1000 * plan.patience
    for (let tries = 1; ; tries++) {
        const got = press(tries)
        if (got) return got
        if (Date.now() >= until) {
            gaveUp.add(1)
            throw OVER
        }
        again.add(1)
        sleep(0.5 + d.next())
    }
}

// The same for a payment, and what the order may then say of itself. The first request alone can be answered with nothing but `paid`. After one that
// was not heard of, the order may be paid already, and that is as good; or the shop still waits for the other service, or the program that asked it is
// gone, and then nobody knows until a minute has passed: the customer presses on, and gives up at last.
function pays(d, number, is) {
    const until = Date.now() + 1000 * plan.patience, paidNow = [is('paid'), is('shipped')]
    for (let tries = 1; ; tries++) {
        const got = ask('POST /orders/{id}/payment', 'POST', `/orders/${number}/payment`, tries > 1 ? [200, 409, 502] : [200, 502], { part: 'payment', body: { card: `good-${d.number}` }, again: true })
        if (got && got.status === 200) {
            if (!got.body.startsWith(`{"id":${number},"status":"paid"`)) {
                complain(`the payment of order ${number}: ${got.body.slice(0, 300)}`)
                throw OVER
            }
            paid.add(1)
            return paidNow
        }
        if (got && got.status === 409) {
            if (got.body.startsWith('{"error":"not to be paid"')) return paidNow
            if (!got.body.startsWith('{"error":"being paid"')) {
                complain(`the payment of order ${number}: ${got.body.slice(0, 300)}`)
                throw OVER
            }
        }
        if (Date.now() >= until) {
            unclear.add(1)
            return [is('paying'), ...paidNow]
        }
        again.add(1)
        sleep(0.5 + d.next())
    }
}

// ---- the visits; how many requests each is made of stands in `VISITS` of load.py

const VISITS = {
    // Somebody who looks around, with no account.
    look(d) {
        for (let i = 0; i < 8; i++) ({ browse, product, image })[d.weighed(plan.look)](d)
    },

    // A customer who buys. One in twenty thinks better of it before they pay, and in a brief check one in two.
    buy(d) {
        const whose = customer(d), id = d.product()
        signed(whose)
        browse(d)
        product(d, id)
        add(id, 1 + d.below(2))
        const total = cart()
        // An order that was made and not heard of is the answer to the same key, with 200: it has no rows left to write, so it is not asked to panic.
        const order = pressed(d, tries => ask('POST /orders', 'POST', '/orders', tries > 1 ? [201, 200] : 201,
                                              { body: { address: whose }, headers: { 'idempotency-key': `${plan.run}-${d.number}` }, again: patient, calm: tries > 1 }))
        placed.add(1)
        const number = order.json('id')
        if (order.json('total') !== total) complain(`order ${number}: ${order.json('total')} in all, and its cart ${total}`)
        const is = status => `{"id":${number},"status":"${status}","total":${total},`
        let begins = is('cancelled')
        if (d.next() < plan.cancels) ask('POST /orders/{id}/cancel', 'POST', `/orders/${number}/cancel`, 200, { begins: `{"id":${number},"status":"cancelled"` })
        else if (patient) begins = pays(d, number, is)
        else {
            const answers = plan.payment === 200
            ask('POST /orders/{id}/payment', 'POST', `/orders/${number}/payment`, plan.payment, { part: 'payment', body: { card: `good-${d.number}` }, begins: answers ? `{"id":${number},"status":"paid"` : '{"error":"no answer' })
            if (answers) paid.add(1)
            // Who runs the shop may have sent it by now.
            begins = answers ? [is('paid'), is('shipped')] : is('paying')
        }
        ask('GET /orders/{id}', 'GET', `/orders/${number}`, 200, { begins })
    },

    // A customer who fills a cart and leaves it.
    fill(d) {
        signed(customer(d))
        browse(d)
        const first = d.product(), second = first === 1 ? 2 : first - 1 - (first % 20 === 1)
        product(d, first)
        add(first, 1)
        ask('PUT /cart/items/{product}', 'PUT', `/cart/items/${first}`, 200, { body: { count: 2 }, begins: `{"product":${first},"count":2}` })
        add(second, 1)
        cart()
        if (d.next() < 0.25) ask('DELETE /cart', 'DELETE', '/cart', 204)
        else ask('DELETE /cart/items/{product}', 'DELETE', `/cart/items/${second}`, 204)
    },

    // A customer who looks after what they ordered before.
    follow(d) {
        signed(customer(d))
        const orders = ask('GET /orders', 'GET', '/orders', 200, { begins: '{"total":' }).json('orders')
        const over = orders.find(one => one.status === 'shipped' || one.status === 'cancelled')
        if (!over) {
            for (let page = 1; page < 4; page++) ask('GET /orders', 'GET', `/orders?page=${page}`, 200)
            return
        }
        ask('GET /orders/{id}', 'GET', `/orders/${over.id}`, 200, { begins: `{"id":${over.id},` })
        ask('GET /orders/{id}/invoice', 'GET', `/orders/${over.id}/invoice`, 200, { begins: `Invoice ${over.id}\n` })
        ask('GET /orders/{id}/events', 'GET', `/orders/${over.id}/events`, 200, { begins: `event: status\ndata: {"status":"${over.status}"}\n\n` })
    },

    // A customer who puts an address right.
    account(d) {
        const whose = customer(d)
        signed(whose)
        ask('GET /session', 'GET', '/session', 200, { begins: `{"id":${whose},` })
        ask('GET /account', 'GET', '/account', 200, { begins: `{"id":${whose},` })
        ask('GET /addresses', 'GET', '/addresses', 200, { begins: '{"addresses":[{"id":' })
        const place = { name: 'Ada', line: '12 Example Street', postcode: '1000', city: 'Town', country: 'GB' }
        const id = ask('POST /addresses', 'POST', '/addresses', 201, { body: place }).json('id')
        ask('PUT /addresses/{id}', 'PUT', `/addresses/${id}`, 200, { body: { ...place, line: '13 Example Street' }, begins: `{"id":${id},` })
        ask('DELETE /addresses/{id}', 'DELETE', `/addresses/${id}`, 204)
    },

    // A customer who signs in with a password, stays a while longer and signs out.
    sign(d) {
        const whose = customer(d)
        ask('POST /session', 'POST', '/session', 200, { body: { email: `customer${whose}@example.com`, password: plan.password }, begins: `{"id":${whose},` })
        ask('POST /session/renew', 'POST', '/session/renew', 200, { begins: `{"id":${whose},` })
        ask('DELETE /session', 'DELETE', '/session', 204)
    },

    // An account from its first day to its last.
    life(d) {
        const name = `Ada ${d.number}`
        ask('POST /customers', 'POST', '/customers', 201, { body: { email: `${plan.run}-${d.number}@example.com`, name: 'Ada', password: plan.password } })
        ask('PUT /account', 'PUT', '/account', 200, { body: { name } })
        ask('PUT /account/password', 'PUT', '/account/password', 204, { body: { password: plan.password, next: 'another long password' } })
        ask('GET /account/sessions', 'GET', '/account/sessions', 200, { begins: '{"sessions":[{"created":' })
        ask('GET /account/export', 'GET', '/account/export', 200, { begins: '{"customer":{"id":' })
        ask('POST /account/close', 'POST', '/account/close', 204, { body: { password: 'another long password' } })
    },

    // Somebody who runs the shop.
    admin(d) {
        const admin = d.below(plan.admins.length), target = plan.kept[0] + d.number % plan.kept[1], id = d.product()
        signed(admin + 1, 'admin', plan.admins[admin])
        ask('POST /session/renew', 'POST', '/session/renew', 200, { begins: `{"id":${admin + 1},` })
        ask('GET /admin/customers', 'GET', `/admin/customers?email=customer${1 + d.below(99)}`, 200, { begins: '{"total":' })
        const orders = ask('GET /admin/orders', 'GET', '/admin/orders?status=paid', 200, { begins: '{"total":' }).json('orders')
        // Another of them may be sending the same one.
        const sent = d.one(orders).id
        ask('POST /orders/{id}/shipment', 'POST', `/orders/${sent}/shipment`, [200, 409])
        ask('GET /stock', 'GET', '/stock?below=1000', 200, { begins: '{"stock":[' })
        ask('POST /stock/{id}', 'POST', `/stock/${id}`, 200, { body: { change: 1 }, begins: `{"product":${id},` })
        ask('POST /stock/{id}', 'POST', `/stock/${id}`, 200, { body: { change: -1 }, begins: `{"product":${id},` })
        const day = String(1 + d.below(27)).padStart(2, '0'), next = String(Number(day) + 1).padStart(2, '0'), month = String(1 + d.below(11)).padStart(2, '0')
        const days = `from=2026-${month}-${day}&to=2026-${month}-${next}`
        ask('GET /reports/days', 'GET', `/reports/days?${days}`, 200, { begins: '{"days":[' })
        ask('GET /reports/best', 'GET', `/reports/best?${days}`, 200, { begins: '{"products":[' })
        ask('GET /reports/sales.csv', 'GET', `/reports/sales.csv?${days}`, 200, { begins: 'order,created,customer,product,name,count,price,total\n' })
        ask('GET /reports/stock.csv', 'GET', '/reports/stock.csv', 200, { begins: 'product,sku,name,count\n' })
        ask('PUT /admin/customers/{id}/role', 'PUT', `/admin/customers/${target}/role`, 200, { body: { role: 'customer' }, begins: `{"id":${target},` })
        ask('DELETE /admin/customers/{id}/sessions', 'DELETE', `/admin/customers/${target}/sessions`, 204)
    },

    // Somebody who runs the shop puts a product in, changes it, gives it a picture and takes it out again.
    catalog(d) {
        const admin = d.below(plan.admins.length), thing = { name: 'A new lamp', description: 'made by hand', category: 'new', price: 1990 }
        signed(admin + 1, 'admin', plan.admins[admin])
        const made = ask('POST /products', 'POST', '/products', 201, { body: { sku: `${plan.run}-${d.number}`, ...thing, stock: 5 } }).json('id')
        ask('PUT /products/{id}', 'PUT', `/products/${made}`, 200, { body: { ...thing, price: 2990, active: true }, begins: `{"id":${made},` })
        ask('PUT /products/{id}/image', 'PUT', `/products/${made}/image`, 200, { body: picture, type: 'image/png', begins: '{"sha256":"' })
        ask('DELETE /products/{id}', 'DELETE', `/products/${made}`, 204)
    },

    // What looks after the service itself.
    ops(d) {
        const which = d.weighed([['/health', 0.4], ['/ready', 0.4], ['/metrics', 0.2]])
        // Where the servers of a shop are stopped one after the other, one that is told to stop says for a while that it is not ready:
        // that is its answer, and no request that was lost.
        const leaving = plan.stops && which === '/ready'
        ask(`GET ${which}`, 'GET', which, leaving ? [200, 503] : 200, { leaving })
    },

    // A request that is refused, as those of a wrong program, an old link and a scanner are.
    wrong(d) {
        const refused = (method, path, status, more) => ask(REFUSED, method, path, status, more)
        const kind = d.below(8)
        if (kind === 0) refused('GET', '/wp-login.php', 404)
        else if (kind === 1) refused('GET', '/products/999999999', 404)
        else if (kind === 2) refused('GET', '/cart', 401)
        else if (kind === 3) refused('DELETE', '/products', 405)
        else if (kind === 4) refused('GET', '/products?size=1000', 422, { begins: '{"error":"invalid","field":"size"}' })
        else if (kind === 5) refused('POST', '/session', 415, { body: 'email=a&password=b', type: 'application/x-www-form-urlencoded' })
        else {
            signed(customer(d))
            if (kind === 6) refused('POST', '/cart/items', 400, { body: '{"product":1,', type: 'application/json' })
            else refused('POST', '/orders', 400, { body: { address: 1 }, begins: '{"error":"no key"}' })
        }
    },

    // The same page each time, to hold k6 to another tool.
    one() {
        ask('GET /products/{id}', 'GET', '/products/17', 200)
    },
}
const REFUSED = 'refused'

// ---- the scenarios

// Anything else that is thrown is an answer nothing can be made of, such as JSON that breaks off: k6 itself would only write a line of it.
function visit(work) {
    try {
        work()
    } catch (e) {
        if (e !== OVER) complain(String(e))
    }
}

// Each virtual user opens its connection before the load begins, or the first seconds of that would be handshakes. They come one after another.
export function connect() {
    sleep((exec.vu.idInTest - 1) * plan.apart)
    const got = http.get(`${plan.base}/health`, { tags: { name: 'connect', part: 'connect' }, timeout: '10s' })
    if (got.status !== 200) complain(`a connection could not be opened: ${got.status} ${got.error}`)
}

export function mix() {
    const number = exec.scenario.iterationInTest
    if (number === 0) {
        began.add(exec.scenario.startTime)
        // `trouble.py` waits for this line: what goes wrong does so a while after the load began.
        if (patient) console.log(`began ${exec.scenario.startTime}`)
    }
    late.add(Date.now() - exec.scenario.startTime - number * 1000 / plan.rate)
    minute = String(Math.floor(number / plan.rate / 60))
    // In a check the first are one of each kind in turn, or it would leave out what is rare. Where it is measured that would be four passwords at once.
    const d = draws(number), kind = number < plan.turns * KINDS.length ? KINDS[number % KINDS.length] : d.weighed(plan.visits)
    fate = plan.panics ? draws(1e9 + number) : null
    visit(() => VISITS[kind](d))
}

// All of them within a second, each with a connection of its own; they stay and look around.
export function morning() {
    const d = draws(exec.scenario.iterationInTest)
    if (d.number === 0) began.add(exec.scenario.startTime)
    visit(() => {
        const first = ask('GET /products', 'GET', '/products', 200, { part: 'first', begins: '{"total":' })
        opened.add(first.timings.blocked + first.timings.duration)
        for (let i = 0; i < 4; i++) {
            sleep(plan.pause * (1 + 2 * d.next()))
            ;({ browse, product, image })[d.weighed(plan.look)](d)
        }
    })
}

// A sale: everybody has it in the cart, looks at the page and presses at the same moment. Who hears nothing or `try again` presses again, with the same key.
export function sale() {
    const round = exec.vu.iterationInScenario, buyer = plan.customers[0] + round * plan.buyers + exec.vu.idInTest - 1
    if (round === 0) began.add(exec.scenario.startTime)
    visit(() => {
        signed(buyer)
        ask('GET /cart', 'GET', '/cart', 200, { begins: '{"items":[{"product":' })
        sleep(Math.max(0, exec.scenario.startTime + (round + 1) * plan.every - Date.now()) / 1000)
        const pressed = Date.now()
        for (let tries = 0; tries < 20; tries++) {
            const got = ask('POST /orders', 'POST', '/orders', [201, 409], { body: { address: buyer }, headers: { 'idempotency-key': `${plan.run}-${round}` }, again: true })
            if (!got) {
                again.add(1)
                sleep(0.1)
                continue
            }
            if (got.status === 201) placed.add(1)
            else if (got.body.startsWith('{"error":"sold out"')) soldout.add(1)
            else complain(`POST /orders in the sale: ${got.body}`)
            told.add(Date.now() - pressed)
            return
        }
    })
}

export function handleSummary(seen) {
    return { [plan.summary]: JSON.stringify(seen) }
}
