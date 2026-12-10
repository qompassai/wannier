package main

import (
	"fmt"
	"os"
	"strconv"
	"time"
)

// Config is the service's entire runtime configuration. Every field
// has an explicit default; the environment only overrides. There is
// no config file and no hidden state — what `env` shows is what runs.
type Config struct {
	// Addr is the listen address (host:port).
	Addr string
	// ReadHeaderTimeout bounds slow-header (slowloris) clients.
	ReadHeaderTimeout time.Duration
	// ShutdownTimeout bounds graceful shutdown after SIGINT/SIGTERM.
	ShutdownTimeout time.Duration
	// MaxBodyBytes bounds any single JSON request body.
	MaxBodyBytes int64
	// MaxItems bounds the in-memory store.
	MaxItems int
}

// Defaults, named so tests and docs cite the same numbers.
const (
	defaultAddr              = ":8080"
	defaultReadHeaderTimeout = 5 * time.Second
	defaultShutdownTimeout   = 10 * time.Second
	defaultMaxBodyBytes      = int64(1 << 20) // 1 MiB
	defaultMaxItems          = 10000
)

// LoadConfig reads configuration from the environment, applying the
// defaults above. An unparsable override is a startup error, never a
// silent fallback: a service that ignored its operator's setting is
// worse than one that refuses to start.
func LoadConfig() (Config, error) {
	cfg := Config{
		Addr:              defaultAddr,
		ReadHeaderTimeout: defaultReadHeaderTimeout,
		ShutdownTimeout:   defaultShutdownTimeout,
		MaxBodyBytes:      defaultMaxBodyBytes,
		MaxItems:          defaultMaxItems,
	}
	if v := os.Getenv("ADDR"); v != "" {
		cfg.Addr = v
	}
	if v := os.Getenv("READ_HEADER_TIMEOUT"); v != "" {
		d, err := time.ParseDuration(v)
		if err != nil {
			return Config{}, fmt.Errorf("READ_HEADER_TIMEOUT: %w", err)
		}
		cfg.ReadHeaderTimeout = d
	}
	if v := os.Getenv("SHUTDOWN_TIMEOUT"); v != "" {
		d, err := time.ParseDuration(v)
		if err != nil {
			return Config{}, fmt.Errorf("SHUTDOWN_TIMEOUT: %w", err)
		}
		cfg.ShutdownTimeout = d
	}
	if v := os.Getenv("MAX_BODY_BYTES"); v != "" {
		n, err := strconv.ParseInt(v, 10, 64)
		if err != nil || n <= 0 {
			return Config{}, fmt.Errorf("MAX_BODY_BYTES: %q is not a positive integer", v)
		}
		cfg.MaxBodyBytes = n
	}
	if v := os.Getenv("MAX_ITEMS"); v != "" {
		n, err := strconv.Atoi(v)
		if err != nil || n <= 0 {
			return Config{}, fmt.Errorf("MAX_ITEMS: %q is not a positive integer", v)
		}
		cfg.MaxItems = n
	}
	return cfg, nil
}
