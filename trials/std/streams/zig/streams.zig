//! `streams`: the contracts of a stream of bytes of SG, `IReader` and `IWriter`, measured against
//! Zig's `Io.Reader` and `Io.Writer`. Four ways of using them:
//!
//!     streams copy IN OUT     IN copied to OUT through the interfaces, 64 KB at a time
//!     streams small IN OUT    the same, 16 bytes at a time
//!     streams wrap IN OUT     IN through a reader that wraps any reader and gives small letters
//!                             as capitals, 4 KB at a time
//!     streams memory IN       IN read whole, then read from a reader over those bytes into a
//!                             writer of the program that adds them up, 64 bytes at a time:
//!                             nothing of the system between the calls
//!
//! Each prints how many bytes went through; `memory` their sum too. A file that cannot be read or
//! written is told on the standard error, with exit code 1; a wrong use, with 2.
//!
//! An `Io.Reader` and an `Io.Writer` hold a buffer of their own in front of their table of
//! functions, so a small read or write is a copy out of that buffer and reaches the table only
//! when it is empty or full: that is how Zig's interface is made, and it is used as it is.

const std = @import("std");
const Io = std.Io;

/// Gives the small letters of any reader as capitals.
const Capitals = struct {
    inner: *Io.Reader,
    interface: Io.Reader,

    fn init(inner: *Io.Reader, buffer: []u8) Capitals {
        return .{ .inner = inner, .interface = .{ .vtable = &.{ .stream = stream }, .buffer = buffer, .seek = 0, .end = 0 } };
    }

    fn stream(r: *Io.Reader, w: *Io.Writer, limit: Io.Limit) Io.Reader.StreamError!usize {
        const self: *Capitals = @fieldParentPtr("interface", r);
        const room = limit.slice(try w.writableSliceGreedy(1));
        const got = try self.inner.readSliceShort(room[0..@min(room.len, 4096)]);
        if (got == 0) return error.EndOfStream;
        for (room[0..got]) |*b| {
            if (b.* >= 97 and b.* <= 122) b.* -= 32;
        }
        w.advance(got);
        return got;
    }
};

/// A writer that adds up what it is given.
const Sum = struct {
    count: u64 = 0,
    sum: u64 = 0,
    interface: Io.Writer,

    fn init(buffer: []u8) Sum {
        return .{ .interface = .{ .vtable = &.{ .drain = drain }, .buffer = buffer } };
    }

    fn add(self: *Sum, bytes: []const u8) void {
        for (bytes) |b| self.sum += b;
        self.count += bytes.len;
    }

    fn drain(w: *Io.Writer, data: []const []const u8, splat: usize) Io.Writer.Error!usize {
        const self: *Sum = @fieldParentPtr("interface", w);
        self.add(w.buffered());
        w.end = 0;
        var taken: usize = 0;
        for (data[0 .. data.len - 1]) |bytes| {
            self.add(bytes);
            taken += bytes.len;
        }
        const last = data[data.len - 1];
        for (0..splat) |_| self.add(last);
        return taken + last.len * splat;
    }
};

/// Written once for every reader and every writer.
fn copy(source: *Io.Reader, target: *Io.Writer, buffer: []u8) !u64 {
    var total: u64 = 0;
    while (true) {
        const got = try source.readSliceShort(buffer);
        if (got == 0) {
            try target.flush();
            return total;
        }
        try target.writeAll(buffer[0..got]);
        total += got;
    }
}

fn files(io: Io, gpa: std.mem.Allocator, mode: []const u8, input: []const u8, output: []const u8, out: *Io.Writer) !void {
    const from = try Io.Dir.cwd().openFile(io, input, .{});
    defer from.close(io);
    const to = try Io.Dir.cwd().createFile(io, output, .{});
    defer to.close(io);
    const in_buffer = try gpa.alloc(u8, 65536);
    const out_buffer = try gpa.alloc(u8, 65536);
    var file_reader = from.readerStreaming(io, in_buffer);
    var file_writer = to.writerStreaming(io, out_buffer);
    const target = &file_writer.interface;
    var total: u64 = 0;
    if (std.mem.eql(u8, mode, "wrap")) {
        var capitals = Capitals.init(&file_reader.interface, &.{});
        total = try copy(&capitals.interface, target, try gpa.alloc(u8, 4096));
    } else {
        const size: usize = if (std.mem.eql(u8, mode, "small")) 16 else 65536;
        total = try copy(&file_reader.interface, target, try gpa.alloc(u8, size));
    }
    try out.print("{d}\n", .{total});
}

fn memory(io: Io, gpa: std.mem.Allocator, input: []const u8, out: *Io.Writer) !void {
    const held = try Io.Dir.cwd().readFileAlloc(io, input, gpa, .unlimited);
    var source: Io.Reader = .fixed(held);
    var sum = Sum.init(&.{});
    var buffer: [64]u8 = undefined;
    _ = try copy(&source, &sum.interface, &buffer);
    try out.print("{d} {d}\n", .{ sum.count, sum.sum });
}

pub fn main(init: std.process.Init) !u8 {
    const io = init.io;
    const arena = init.arena.allocator();
    const args = try init.minimal.args.toSlice(arena);
    const eql = std.mem.eql;
    const known = (args.len == 4 and (eql(u8, args[1], "copy") or eql(u8, args[1], "small") or eql(u8, args[1], "wrap"))) or
        (args.len == 3 and eql(u8, args[1], "memory"));
    if (!known) {
        std.debug.print("usage: streams copy IN OUT | small IN OUT | wrap IN OUT | memory IN\n", .{});
        return 2;
    }
    var out_buffer: [256]u8 = undefined;
    var out_file: Io.File.Writer = .init(.stdout(), io, &out_buffer);
    const out = &out_file.interface;
    const done = if (eql(u8, args[1], "memory")) memory(io, arena, args[2], out) else files(io, arena, args[1], args[2], args[3], out);
    done catch |err| {
        std.debug.print("streams: {s}\n", .{@errorName(err)});
        return 1;
    };
    try out.flush();
    return 0;
}
