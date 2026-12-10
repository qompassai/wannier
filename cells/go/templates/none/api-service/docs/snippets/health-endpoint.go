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
