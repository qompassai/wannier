package main

// Adversarial tests: malformed, oversized, and out-of-contract input.
// Every case must fail closed with a 4xx/5xx of the documented shape —
// never a panic, a hang, or a partially-applied write.

import (
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
)

func TestMalformedJSONRejected(t *testing.T) {
	ts := testServer(t)
	resp, err := http.Post(ts.URL+"/items", "application/json", strings.NewReader(`{"name":`))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusBadRequest {
		t.Fatalf("status = %d, want 400", resp.StatusCode)
	}
}

func TestUnknownFieldRejected(t *testing.T) {
	ts := testServer(t)
	resp, err := http.Post(ts.URL+"/items", "application/json",
		strings.NewReader(`{"name":"x","admin":true}`))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusBadRequest {
		t.Fatalf("status = %d, want 400 (unknown fields are rejected)", resp.StatusCode)
	}
}

func TestEmptyNameRejected(t *testing.T) {
	ts := testServer(t)
	resp, err := http.Post(ts.URL+"/items", "application/json", strings.NewReader(`{"name":""}`))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusBadRequest {
		t.Fatalf("status = %d, want 400", resp.StatusCode)
	}
}

func TestOverlongNameRejected(t *testing.T) {
	ts := testServer(t)
	body := `{"name":"` + strings.Repeat("a", maxNameBytes+1) + `"}`
	resp, err := http.Post(ts.URL+"/items", "application/json", strings.NewReader(body))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusBadRequest {
		t.Fatalf("status = %d, want 400", resp.StatusCode)
	}
}

func TestOversizedBodyRejected(t *testing.T) {
	cfg, err := LoadConfig()
	if err != nil {
		t.Fatal(err)
	}
	cfg.MaxBodyBytes = 16
	log := slog.New(slog.NewJSONHandler(io.Discard, nil))
	ts := httptest.NewServer(NewServer(cfg, NewStore(cfg.MaxItems), log).Routes())
	defer ts.Close()

	body := `{"name":"` + strings.Repeat("b", 1024) + `"}`
	resp, err := http.Post(ts.URL+"/items", "application/json", strings.NewReader(body))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusBadRequest {
		t.Fatalf("status = %d, want 400 (body over MaxBodyBytes)", resp.StatusCode)
	}
}

func TestUnknownItemIs404(t *testing.T) {
	ts := testServer(t)
	resp, err := http.Get(ts.URL + "/items/item-999")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusNotFound {
		t.Fatalf("status = %d, want 404", resp.StatusCode)
	}
}

func TestWrongMethodIs405(t *testing.T) {
	ts := testServer(t)
	req, err := http.NewRequest(http.MethodDelete, ts.URL+"/items", nil)
	if err != nil {
		t.Fatal(err)
	}
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusMethodNotAllowed {
		t.Fatalf("status = %d, want 405", resp.StatusCode)
	}
}

func TestStoreFullFailsClosed(t *testing.T) {
	cfg, err := LoadConfig()
	if err != nil {
		t.Fatal(err)
	}
	cfg.MaxItems = 1
	log := slog.New(slog.NewJSONHandler(io.Discard, nil))
	ts := httptest.NewServer(NewServer(cfg, NewStore(cfg.MaxItems), log).Routes())
	defer ts.Close()

	for i, want := range []int{http.StatusCreated, http.StatusServiceUnavailable} {
		resp, err := http.Post(ts.URL+"/items", "application/json", strings.NewReader(`{"name":"x"}`))
		if err != nil {
			t.Fatal(err)
		}
		_ = resp.Body.Close()
		if resp.StatusCode != want {
			t.Fatalf("create %d: status = %d, want %d", i, resp.StatusCode, want)
		}
	}
}

func TestBadConfigValueFailsStartup(t *testing.T) {
	t.Setenv("MAX_ITEMS", "not-a-number")
	if _, err := LoadConfig(); err == nil {
		t.Fatal("LoadConfig accepted a non-numeric MAX_ITEMS")
	}
	t.Setenv("MAX_ITEMS", "-5")
	if _, err := LoadConfig(); err == nil {
		t.Fatal("LoadConfig accepted a negative MAX_ITEMS")
	}
	t.Setenv("MAX_ITEMS", "")
	t.Setenv("READ_HEADER_TIMEOUT", "eventually")
	if _, err := LoadConfig(); err == nil {
		t.Fatal("LoadConfig accepted an unparsable READ_HEADER_TIMEOUT")
	}
}
