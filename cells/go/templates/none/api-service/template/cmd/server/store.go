package main

import (
	"errors"
	"sort"
	"strconv"
	"sync"
)

// Item is the service's one resource. The JSON shape is the API
// contract; field tags are load-bearing.
type Item struct {
	ID   string `json:"id"`
	Name string `json:"name"`
}

// Bounds for Item, named and enforced at the store boundary so no
// caller can smuggle an out-of-contract value in.
const (
	maxNameBytes = 200
)

var (
	ErrStoreFull   = errors.New("store is full")
	ErrNameEmpty   = errors.New("name is empty")
	ErrNameTooLong = errors.New("name exceeds maximum length")
	ErrNotFound    = errors.New("item not found")
)

// Store is a bounded in-memory item store. It is safe for concurrent
// use. IDs are sequential ("item-1", "item-2", …) — deterministic,
// which keeps tests and logs readable; a durable service replaces
// this type behind the same method set.
type Store struct {
	mu     sync.RWMutex
	max    int
	nextID int
	items  map[string]Item
}

func NewStore(max int) *Store {
	return &Store{max: max, items: make(map[string]Item)}
}

// Create validates and inserts a new item.
func (s *Store) Create(name string) (Item, error) {
	if name == "" {
		return Item{}, ErrNameEmpty
	}
	if len(name) > maxNameBytes {
		return Item{}, ErrNameTooLong
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	if len(s.items) >= s.max {
		return Item{}, ErrStoreFull
	}
	s.nextID++
	it := Item{ID: "item-" + strconv.Itoa(s.nextID), Name: name}
	s.items[it.ID] = it
	return it, nil
}

// Get returns one item by ID.
func (s *Store) Get(id string) (Item, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()
	it, ok := s.items[id]
	if !ok {
		return Item{}, ErrNotFound
	}
	return it, nil
}

// List returns all items in ID order (stable across calls).
func (s *Store) List() []Item {
	s.mu.RLock()
	defer s.mu.RUnlock()
	out := make([]Item, 0, len(s.items))
	for _, it := range s.items {
		out = append(out, it)
	}
	sort.Slice(out, func(i, j int) bool { return out[i].ID < out[j].ID })
	return out
}
