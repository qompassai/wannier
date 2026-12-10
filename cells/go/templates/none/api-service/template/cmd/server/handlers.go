package main

import (
	"encoding/json"
	"errors"
	"log/slog"
	"net/http"
)

// Server wires the HTTP surface to the store. Construct it with
// NewServer; the zero value is not usable.
type Server struct {
	cfg   Config
	store *Store
	log   *slog.Logger
}

func NewServer(cfg Config, store *Store, log *slog.Logger) *Server {
	return &Server{cfg: cfg, store: store, log: log}
}

// Routes returns the mux. Method-and-pattern routing is the Go 1.22+
// standard-library ServeMux shape: a wrong method on a known path is
// a 405 from the mux itself, an unknown path a 404.
func (s *Server) Routes() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /healthz", s.handleHealth)
	mux.HandleFunc("GET /items", s.handleListItems)
	mux.HandleFunc("POST /items", s.handleCreateItem)
	mux.HandleFunc("GET /items/{id}", s.handleGetItem)
	return s.withLogging(mux)
}

type healthResponse struct {
	Status string `json:"status"`
}

func (s *Server) handleHealth(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, http.StatusOK, healthResponse{Status: "ok"})
}

func (s *Server) handleListItems(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, http.StatusOK, s.store.List())
}

type createItemRequest struct {
	Name string `json:"name"`
}

func (s *Server) handleCreateItem(w http.ResponseWriter, r *http.Request) {
	var req createItemRequest
	dec := json.NewDecoder(http.MaxBytesReader(w, r.Body, s.cfg.MaxBodyBytes))
	dec.DisallowUnknownFields()
	if err := dec.Decode(&req); err != nil {
		writeError(w, http.StatusBadRequest, "invalid JSON body")
		return
	}
	it, err := s.store.Create(req.Name)
	switch {
	case err == nil:
		writeJSON(w, http.StatusCreated, it)
	case errors.Is(err, ErrNameEmpty):
		writeError(w, http.StatusBadRequest, "name is required")
	case errors.Is(err, ErrNameTooLong):
		writeError(w, http.StatusBadRequest, "name is too long")
	case errors.Is(err, ErrStoreFull):
		writeError(w, http.StatusServiceUnavailable, "store is full")
	default:
		s.log.Error("create item", "err", err)
		writeError(w, http.StatusInternalServerError, "internal error")
	}
}

func (s *Server) handleGetItem(w http.ResponseWriter, r *http.Request) {
	it, err := s.store.Get(r.PathValue("id"))
	if errors.Is(err, ErrNotFound) {
		writeError(w, http.StatusNotFound, "item not found")
		return
	}
	if err != nil {
		s.log.Error("get item", "err", err)
		writeError(w, http.StatusInternalServerError, "internal error")
		return
	}
	writeJSON(w, http.StatusOK, it)
}

type errorResponse struct {
	Error string `json:"error"`
}

// writeJSON is the one place responses are encoded, so the content
// type and shape cannot drift between handlers.
func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

func writeError(w http.ResponseWriter, status int, msg string) {
	writeJSON(w, status, errorResponse{Error: msg})
}
