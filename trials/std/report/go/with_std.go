//go:build !klauspost

package main

import "compress/gzip"

var newPacker = gzip.NewWriterLevel
