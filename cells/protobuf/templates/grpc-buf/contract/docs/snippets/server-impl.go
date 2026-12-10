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
