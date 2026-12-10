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
