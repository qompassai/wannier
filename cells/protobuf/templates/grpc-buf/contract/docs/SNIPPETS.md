# Snippets

Idiomatic fragments for this template, pinned to the same versions
as the payload (Buf 1.76.0, protoc 36.2, grpc-go v1.85.1,
protobuf-go v1.36.12, protoc-gen-go-grpc v1.6.2). Each snippet is a
file under `docs/snippets/`; the code blocks below are identical to
those files. Every snippet is referenced by the rule it demonstrates
(`docs/RULES.md`).

**Snippet gate (mechanism).** Proto snippets: the gate assembles a
scratch Buf module — the payload's `buf.yaml` lint/breaking config
with each snippet placed at the directory matching its package —
and runs `buf build` + `buf lint` over all of them. Go snippets:
they carry the cell's `{{ project_name }}` placeholder in import
paths, exactly as payload files do; the gate renders each snippet
with the render's answers, copies it into the rendered project at
`internal/snippetscheck/`, and runs `go build ./internal/snippetscheck/`
after `scripts/gen.sh` has generated the stubs. A snippet that does
not pass is a defect on the same footing as a failing test.

The first snippet is the task the template's own hello-surface
touches; the rest are the next three things every contract project
does next (add a field, remove a field, start a new version), plus
the two serving-side fragments.

## Hello contract — versioned package, one service (rule contract-shape-001)

File: `docs/snippets/hello_contract.proto`

```proto
syntax = "proto3";

// Snippet for rule contract-shape-001 (see ../RULES.md): the smallest
// real contract — a versioned package, one service, request/response
// pairs named after the rpc.
package example.snippets.hello.v1;

option go_package = "example.com/snippets/gen/go/example/snippets/hello/v1;hellov1";

// HelloService is the canonical first contract service.
service HelloService {
  // SayHello greets the named caller.
  rpc SayHello(SayHelloRequest) returns (SayHelloResponse);
}

message SayHelloRequest {
  // Caller name, 1..128 characters (validated server-side).
  string name = 1;
}

message SayHelloResponse {
  // The greeting, e.g. "hello, rose".
  string greeting = 1;
}
```

## Additive change — fresh number, new rpc (rule contract-evolve-001)

File: `docs/snippets/additive_change.proto`

```proto
syntax = "proto3";

// Snippet for rule contract-evolve-001 (see ../RULES.md): an additive
// change. This file is the AFTER state of a v1 contract that gained:
//   - a new field (display_name = 5) with a FRESH number — 2, 3, 4 were
//     already taken, and no existing number changed meaning;
//   - a new rpc (GetProfile) — old clients simply never call it.
// `buf breaking` (FILE rules) passes on this change; that is the test
// for "additive".
package example.snippets.additive.v1;

option go_package = "example.com/snippets/gen/go/example/snippets/additive/v1;additivev1";

// ProfileService serves consumer profiles.
service ProfileService {
  // GetSummary returns the short profile (the original rpc).
  rpc GetSummary(GetSummaryRequest) returns (GetSummaryResponse);
  // GetProfile returns the full profile (added later, additively).
  rpc GetProfile(GetProfileRequest) returns (GetProfileResponse);
}

message GetSummaryRequest {
  // Consumer name to look up.
  string name = 1;
}

message GetSummaryResponse {
  // Consumer name, echoed.
  string name = 1;
  // Package that served the call.
  string contract_package = 2;
  // Server receive time, seconds since the Unix epoch.
  int64 served_at_unix_seconds = 3;
  // Short biography (added in the second release of this package).
  string bio = 4;
  // Display name (the additive field this snippet demonstrates:
  // fresh number 5, no existing field touched).
  string display_name = 5;
}

message GetProfileRequest {
  // Consumer name to look up.
  string name = 1;
}

message GetProfileResponse {
  // The full summary, embedded by composition — messages are reused,
  // never copy-pasted into a second shape.
  GetSummaryResponse summary = 1;
}
```

## Field removal — reserve number and name (rule contract-evolve-002)

File: `docs/snippets/reserved_fields.proto`

```proto
syntax = "proto3";

// Snippet for rule contract-evolve-002 (see ../RULES.md): removing a
// field. This file is the AFTER state of a message that once had
//   string legacy_token = 2;
//   string draft_note  = 5;
//   int32  draft_score = 6;
//   string draft_flag  = 7;
// The fields are gone; their numbers AND names are reserved in the
// same change, so neither can ever be reused for a different meaning.
// Buf lint does not enforce the reservation — the breaking gate plus
// review do; this snippet is the shape to copy.
package example.snippets.reserved.v1;

option go_package = "example.com/snippets/gen/go/example/snippets/reserved/v1;reservedv1";

message SessionRecord {
  // Session identifier (kept).
  string session_id = 1;
  // Consumer name (kept).
  string consumer_name = 3;
  // Creation time, seconds since the Unix epoch (kept).
  int64 created_at_unix_seconds = 4;
  // Display label (added after the removals; takes the next FREE
  // number, 8 — never a reserved one).
  string label = 8;

  reserved 2, 5 to 7;
  reserved "legacy_token", "draft_note", "draft_score", "draft_flag";
}
```

## New version package — incompatible change (rule contract-evolve-003)

File: `docs/snippets/next_version.proto`

```proto
syntax = "proto3";

// Snippet for rule contract-evolve-003 (see ../RULES.md): an
// incompatible change ships as a NEW VERSION PACKAGE. In
// example.snippets.hello.v1, SayHelloResponse.greeting was a plain
// string; the product now needs structured greeting parts. Retyping
// field 1 in v1 would corrupt every existing consumer, so v2 exists
// alongside v1: servers implement both, consumers migrate, then v1
// is deprecated whole-package. Nothing in v1 changes.
package example.snippets.hello.v2;

option go_package = "example.com/snippets/gen/go/example/snippets/hello/v2;hellov2";

// HelloService is the v2 contract: same rpc name, richer response.
service HelloService {
  // SayHello greets the named caller with structured parts.
  rpc SayHello(SayHelloRequest) returns (SayHelloResponse);
}

message SayHelloRequest {
  // Caller name, 1..128 characters (validated server-side).
  string name = 1;
}

message SayHelloResponse {
  // The greeting parts (the incompatible change that forced v2:
  // v1's field 1 was a single string).
  GreetingParts greeting = 1;
}

message GreetingParts {
  // Salutation, e.g. "hello".
  string salutation = 1;
  // The name greeted.
  string name = 2;
}
```

## Server implementation — embed Unimplemented, validate (rule contract-serve-001)

File: `docs/snippets/server-impl.go`

```go
// Snippet for rule contract-serve-001 (see ../RULES.md): a server
// implementation embeds the generated Unimplemented*Server (so a new
// rpc added to the contract cannot silently break compilation of
// existing servers), validates at the boundary with named bounds,
// and returns status errors — never bare strings — to the wire.
//
// Gate: this file compiles inside the rendered project (copied to
// internal/snippetscheck/) against the generated stubs.
package snippets

import (
	"context"
	"time"

	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/status"

	corev1 "example.com/{{ project_name }}/gen/go/example/core/v1"
)

// GreetingNameLengthMax is the bound this snippet's handler enforces.
const GreetingNameLengthMax = 128

// InfoServer is a minimal CoreService implementation.
type InfoServer struct {
	corev1.UnimplementedCoreServiceServer
}

// GetInfo implements the contract's identity call.
func (InfoServer) GetInfo(ctx context.Context, req *corev1.GetInfoRequest) (*corev1.GetInfoResponse, error) {
	if err := ctx.Err(); err != nil {
		return nil, status.FromContextError(err).Err()
	}
	name := req.GetName()
	if len(name) == 0 || len(name) > GreetingNameLengthMax {
		return nil, status.Errorf(codes.InvalidArgument,
			"name length must be 1..%d characters", GreetingNameLengthMax)
	}
	return &corev1.GetInfoResponse{
		Name:                name,
		ContractPackage:     "example.core.v1",
		ServedAtUnixSeconds: time.Now().Unix(),
	}, nil
}
```

## Client call — deadline + identity assertion (rule contract-serve-002)

File: `docs/snippets/client-call.go`

```go
// Snippet for rule contract-serve-002 (see ../RULES.md): a client
// call always carries a deadline. The caller passes its context in;
// the snippet derives a bounded child context, checks the response
// against the contract (the package assertion), and wraps errors
// with the operation name.
//
// Gate: this file compiles inside the rendered project (copied to
// internal/snippetscheck/) against the generated stubs.
package snippets

import (
	"context"
	"fmt"
	"time"

	corev1 "example.com/{{ project_name }}/gen/go/example/core/v1"
)

// GetInfoCallTimeout bounds one GetInfo call.
const GetInfoCallTimeout = 5 * time.Second

// CallGetInfo calls GetInfo with a deadline and asserts the serving
// contract package, catching a version-package mix-up at the first
// call instead of at the first corrupt payload.
func CallGetInfo(ctx context.Context, client corev1.CoreServiceClient, name string) (*corev1.GetInfoResponse, error) {
	callCtx, cancel := context.WithTimeout(ctx, GetInfoCallTimeout)
	defer cancel()
	resp, err := client.GetInfo(callCtx, &corev1.GetInfoRequest{Name: name})
	if err != nil {
		return nil, fmt.Errorf("GetInfo(%q): %w", name, err)
	}
	if resp.GetContractPackage() != "example.core.v1" {
		return nil, fmt.Errorf("GetInfo(%q): served by %q, want example.core.v1",
			name, resp.GetContractPackage())
	}
	return resp, nil
}
```

