package snippets

import (
	"fmt"
	"os"
	"strconv"
	"time"
)

// Config carries explicit defaults; the environment only overrides.
// An unparsable override is an error, never a silent fallback.
type Config struct {
	Addr            string
	ShutdownTimeout time.Duration
	MaxBodyBytes    int64
}

// LoadConfigFromEnv builds a Config from the process environment.
func LoadConfigFromEnv() (Config, error) {
	cfg := Config{
		Addr:            ":8080",
		ShutdownTimeout: 10 * time.Second,
		MaxBodyBytes:    1 << 20,
	}
	if v := os.Getenv("ADDR"); v != "" {
		cfg.Addr = v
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
	return cfg, nil
}
