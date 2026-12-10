package main

// Validation tests: the contract, exercised the way a correct client
// uses it. Adversarial tests live in adversarial_test.go.

import (
	"encoding/json"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
)

func testServer(t *testing.T) *httptest.Server {
	t.Helper()
	cfg, err := LoadConfig()
	if err != nil {
		t.Fatalf("LoadConfig: %v", err)
	}
	log := slog.New(slog.NewJSONHandler(io.Discard, nil))
	ts := httptest.NewServer(NewServer(cfg, NewStore(cfg.MaxItems), log).Routes())
	t.Cleanup(ts.Close)
	return ts
}

func TestHealth(t *testing.T) {
	ts := testServer(t)
	resp, err := http.Get(ts.URL + "/healthz")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusOK {
		t.Fatalf("status = %d, want 200", resp.StatusCode)
	}
	if ct := resp.Header.Get("Content-Type"); ct != "application/json" {
		t.Fatalf("Content-Type = %q, want application/json", ct)
	}
	var body healthResponse
	if derr := json.NewDecoder(resp.Body).Decode(&body); derr != nil {
		t.Fatal(derr)
	}
	if body.Status != "ok" {
		t.Fatalf("status field = %q, want ok", body.Status)
	}
}

func TestCreateGetListRoundTrip(t *testing.T) {
	ts := testServer(t)

	resp, err := http.Post(ts.URL+"/items", "application/json", strings.NewReader(`{"name":"first"}`))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusCreated {
		t.Fatalf("create status = %d, want 201", resp.StatusCode)
	}
	var created Item
	if derr := json.NewDecoder(resp.Body).Decode(&created); derr != nil {
		t.Fatal(derr)
	}
	if created.ID != "item-1" || created.Name != "first" {
		t.Fatalf("created = %+v, want item-1/first", created)
	}

	resp2, err := http.Get(ts.URL + "/items/" + created.ID)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp2.Body.Close() }()
	if resp2.StatusCode != http.StatusOK {
		t.Fatalf("get status = %d, want 200", resp2.StatusCode)
	}
	var got Item
	if derr := json.NewDecoder(resp2.Body).Decode(&got); derr != nil {
		t.Fatal(derr)
	}
	if got != created {
		t.Fatalf("get = %+v, want %+v", got, created)
	}

	resp3, err := http.Get(ts.URL + "/items")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp3.Body.Close() }()
	var list []Item
	if derr := json.NewDecoder(resp3.Body).Decode(&list); derr != nil {
		t.Fatal(derr)
	}
	if len(list) != 1 || list[0] != created {
		t.Fatalf("list = %+v, want [%+v]", list, created)
	}
}

func TestConfigDefaults(t *testing.T) {
	t.Setenv("ADDR", "")
	t.Setenv("MAX_BODY_BYTES", "")
	cfg, err := LoadConfig()
	if err != nil {
		t.Fatal(err)
	}
	if cfg.Addr != defaultAddr || cfg.MaxBodyBytes != defaultMaxBodyBytes ||
		cfg.MaxItems != defaultMaxItems || cfg.ShutdownTimeout != defaultShutdownTimeout {
		t.Fatalf("defaults not applied: %+v", cfg)
	}
}

func TestConfigEnvOverride(t *testing.T) {
	t.Setenv("ADDR", "127.0.0.1:9999")
	t.Setenv("MAX_ITEMS", "3")
	cfg, err := LoadConfig()
	if err != nil {
		t.Fatal(err)
	}
	if cfg.Addr != "127.0.0.1:9999" || cfg.MaxItems != 3 {
		t.Fatalf("overrides not applied: %+v", cfg)
	}
}

func TestEmptyListIsJSONArray(t *testing.T) {
	ts := testServer(t)
	resp, err := http.Get(ts.URL + "/items")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = resp.Body.Close() }()
	body, err := io.ReadAll(resp.Body)
	if err != nil {
		t.Fatal(err)
	}
	if strings.TrimSpace(string(body)) != "[]" {
		t.Fatalf("empty list body = %q, want []", body)
	}
}
