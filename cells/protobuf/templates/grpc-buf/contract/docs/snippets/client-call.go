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
