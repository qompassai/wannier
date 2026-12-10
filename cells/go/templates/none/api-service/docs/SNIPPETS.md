# Snippets — rules for the plain-Go API service

Idiomatic fragments for this template, pinned to the same version as
the payload (Go 1.27.5, standard library only). Written as rules in
the estate docs-pack rule format (TEMPLATE-STANDARD §6): each rule
is small, individually referenced, and severity-tagged. Each rule's
code block is a file under `docs/snippets/` with identical contents,
and every file compiles against the pin in a scratch module sharing
the payload's Go version (`go build` + `go vet`) — that is the
snippet gate.

The first two rules are the tasks the template's own hello-surface
touches; the rest are the next three things every project does next.


## GO-API-001 — Health endpoint — dependency-free, one shape

- **Severity:** critical
- **File:** `docs/snippets/health-endpoint.go`

A health endpoint reports the process, not its downstreams: no store checks, no external calls, one fixed JSON shape. If it can fail for a downstream reason it is a status page and load balancers will flap on it.

```go
package snippets

import (
	"encoding/json"
	"net/http"
)

// writeJSON is the one place snippet responses are encoded, so the
// content type and shape cannot drift between handlers.
func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

type healthResponse struct {
	Status string `json:"status"`
}

// HealthHandler is the liveness/readiness surface: no dependencies,
// no state, always the same shape. A health endpoint that can fail
// for downstream reasons is a status page, not a health endpoint.
func HealthHandler(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, http.StatusOK, healthResponse{Status: "ok"})
}
```

## GO-API-002 — Create resource — bounded body, unknown fields rejected

- **Severity:** critical
- **File:** `docs/snippets/create-item.go`

Every JSON-decoding handler bounds the body (`http.MaxBytesReader`) and rejects unknown fields (`DisallowUnknownFields`). An unbounded decoder is a memory-exhaustion hole; silently ignored fields hide client bugs until they become data bugs.

```go
package snippets

import (
	"encoding/json"
	"net/http"
)

// Item is the resource shape. The JSON tags are the API contract.
type Item struct {
	ID   string `json:"id"`
	Name string `json:"name"`
}

// ItemCreator is the store surface this handler needs — an interface
// at the consumer, so the handler is testable without the real store.
type ItemCreator interface {
	Create(name string) (Item, error)
}

type createItemRequest struct {
	Name string `json:"name"`
}

type errorResponse struct {
	Error string `json:"error"`
}

// CreateItemHandler decodes one bounded JSON body and creates an
// item. The body is size-bounded with MaxBytesReader and unknown
// fields are rejected: a client that sends fields the API never
// promised to read has a bug, and failing loudly finds it.
func CreateItemHandler(store ItemCreator, maxBodyBytes int64) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		var req createItemRequest
		dec := json.NewDecoder(http.MaxBytesReader(w, r.Body, maxBodyBytes))
		dec.DisallowUnknownFields()
		if err := dec.Decode(&req); err != nil {
			writeJSON(w, http.StatusBadRequest, errorResponse{Error: "invalid JSON body"})
			return
		}
		if req.Name == "" {
			writeJSON(w, http.StatusBadRequest, errorResponse{Error: "name is required"})
			return
		}
		it, err := store.Create(req.Name)
		if err != nil {
			writeJSON(w, http.StatusInternalServerError, errorResponse{Error: "internal error"})
			return
		}
		writeJSON(w, http.StatusCreated, it)
	}
}
```

## GO-API-003 — Configuration — environment only, explicit defaults, fail on bad values

- **Severity:** high
- **File:** `docs/snippets/config-from-env.go`

Configuration comes from the environment with a named default for every value. An unparsable override is a startup error: a service that silently ignores its operator's setting is worse than one that refuses to start.

```go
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
```

## GO-API-004 — Request logging — one structured record, no payloads

- **Severity:** medium
- **File:** `docs/snippets/request-logging.go`

Log one `log/slog` record per request (method, path, status, duration) via a status-recording middleware. Never log headers or bodies: logs are an operations surface, not a data store.

```go
package snippets

import (
	"log/slog"
	"net/http"
	"time"
)

type statusRecorder struct {
	http.ResponseWriter
	status int
}

func (r *statusRecorder) WriteHeader(status int) {
	r.status = status
	r.ResponseWriter.WriteHeader(status)
}

// LoggingMiddleware emits one structured slog record per request:
// method, path, status, duration. No headers, no bodies — logs are
// an operations surface, not a data store.
func LoggingMiddleware(log *slog.Logger, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		start := time.Now()
		rec := &statusRecorder{ResponseWriter: w, status: http.StatusOK}
		next.ServeHTTP(rec, r)
		log.LogAttrs(r.Context(), slog.LevelInfo, "request",
			slog.String("method", r.Method),
			slog.String("path", r.URL.Path),
			slog.Int("status", rec.status),
			slog.Duration("duration", time.Since(start)),
		)
	})
}
```

## GO-API-005 — Graceful shutdown — signal context, bounded drain

- **Severity:** high
- **File:** `docs/snippets/graceful-shutdown.go`

Serve until SIGINT/SIGTERM, then `Shutdown` under a timeout context. In-flight requests finish; a stuck handler cannot hold the process past the bound. Also set `ReadHeaderTimeout` — an HTTP server without one is slowloris-bait.

```go
package snippets

import (
	"context"
	"errors"
	"log/slog"
	"net/http"
	"os/signal"
	"syscall"
	"time"
)

// RunServer serves handler until SIGINT/SIGTERM, then shuts down
// gracefully under a bounded context: in-flight requests finish,
// new connections are refused, and a stuck handler cannot hold the
// process past shutdownTimeout.
func RunServer(addr string, handler http.Handler, shutdownTimeout time.Duration, log *slog.Logger) error {
	srv := &http.Server{
		Addr:              addr,
		Handler:           handler,
		ReadHeaderTimeout: 5 * time.Second,
	}
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()

	errCh := make(chan error, 1)
	go func() {
		log.Info("listening", "addr", addr)
		errCh <- srv.ListenAndServe()
	}()

	select {
	case err := <-errCh:
		if errors.Is(err, http.ErrServerClosed) {
			return nil
		}
		return err
	case <-ctx.Done():
		shutdownCtx, cancel := context.WithTimeout(context.Background(), shutdownTimeout)
		defer cancel()
		if err := srv.Shutdown(shutdownCtx); err != nil {
			return err
		}
		log.Info("shutdown complete")
		return nil
	}
}
```
