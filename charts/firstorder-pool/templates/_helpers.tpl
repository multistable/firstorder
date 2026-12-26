{{- /*
SPDX-License-Identifier: Apache-2.0
*/ -}}

{{- /* The name of an object: the release's, then `.part`'s, and no other. A role of the cloud is
bound to a service account by its namespace and its name, so the names are not values:
`README.md` says so. */ -}}
{{- define "firstorder-pool.name" -}}
{{- printf "%s-%s" .root.Release.Name .part -}}
{{- end -}}

{{- /* What picks the pods of `.part`: the chart, the release and the part. */ -}}
{{- define "firstorder-pool.selector" -}}
app.kubernetes.io/name: {{ .root.Chart.Name }}
app.kubernetes.io/instance: {{ .root.Release.Name }}
app.kubernetes.io/component: {{ .part }}
{{- end -}}

{{- define "firstorder-pool.labels" -}}
{{ include "firstorder-pool.selector" . }}
app.kubernetes.io/managed-by: {{ .root.Release.Service }}
helm.sh/chart: {{ printf "%s-%s" .root.Chart.Name .root.Chart.Version | replace "+" "_" }}
{{- end -}}

{{- /* The image, by its digest alone. */ -}}
{{- define "firstorder-pool.image" -}}
{{- printf "%s@%s" .Values.image.repository .Values.image.digest -}}
{{- end -}}

{{- /* The `restricted` profile of the cluster's pod standards, of a pod: the image's own user,
65532, which is not root, and the runtime's default system calls. Kubernetes would otherwise give
the pod a variable for each Service of its namespace. */ -}}
{{- define "firstorder-pool.pod" -}}
enableServiceLinks: false
securityContext:
  runAsNonRoot: true
  runAsUser: 65532
  runAsGroup: 65532
  seccompProfile:
    type: RuntimeDefault
{{- end -}}

{{- /* The same profile, of a container: no way to more rights than its user has, no capability,
and, which the profile does not ask for, a root that it cannot write. */ -}}
{{- define "firstorder-pool.container" -}}
securityContext:
  allowPrivilegeEscalation: false
  readOnlyRootFilesystem: true
  capabilities:
    drop:
      - ALL
{{- end -}}

{{- /* What a container asks for, from its `resources`: its memory is both what it asks for and its
limit, and each quantity is quoted, so that one such as `1` stays the string that Kubernetes
reads. */ -}}
{{- define "firstorder-pool.resources" -}}
resources:
  requests:
    cpu: {{ .cpu | quote }}
    memory: {{ .memory | quote }}
  limits:
    memory: {{ .memory | quote }}
{{- end -}}

{{- /* Where the pool's runner finds the key that it checks a work order's signature against. */ -}}
{{- define "firstorder-pool.order-key" -}}
/etc/firstorder/orders/order-key
{{- end -}}

{{- /* Where the pool's runner finds the token by which it proves whose pool it is of: the one that
the cluster issues to its service account, or the pool token. */ -}}
{{- define "firstorder-pool.identity" -}}
/etc/firstorder/identity/{{ ternary "identity-token" "pool-token" (hasKey .Values.identity "workload") }}
{{- end -}}

{{- /* The port of the control plane's address: 443, where the address names none. */ -}}
{{- define "firstorder-pool.control-plane.port" -}}
{{- regexFind ":[0-9]+$" .Values.controlPlane | trimPrefix ":" | default "443" -}}
{{- end -}}

{{- /* Pods of the cluster, by a peer of `network`: in a namespace that carries every label of
`namespace`, a pod that carries every label of `pods`. The schema takes one label of each at
least, since a selector of none selects every namespace, or every pod. */ -}}
{{- define "firstorder-pool.network.peer" -}}
- namespaceSelector:
    matchLabels:
      {{- range $label, $value := .namespace }}
      {{ $label | quote }}: {{ $value | quote }}
      {{- end }}
  podSelector:
    matchLabels:
      {{- range $label, $value := .pods }}
      {{ $label | quote }}: {{ $value | quote }}
      {{- end }}
{{- end -}}
