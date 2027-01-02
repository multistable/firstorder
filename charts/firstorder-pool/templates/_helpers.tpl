{{- /*
SPDX-License-Identifier: Apache-2.0
*/ -}}

{{- /* The name of an object: the release's, then `.part`'s, and no other. The token of a
service account names it by its namespace and its name, so the names are not values: `README.md`
says so. */ -}}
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

{{- /* Where the pool's runner finds what the Job of each session is made of: the key
`sessions.json` of the ConfigMap `<release>-sessions`. */ -}}
{{- define "firstorder-pool.sessions.file" -}}
/etc/firstorder/sessions/sessions.json
{{- end -}}

{{- /* Where the pool's runner finds the token by which it proves whose pool it is of: the one that
the cluster issues to its service account, or the pool token. */ -}}
{{- define "firstorder-pool.identity" -}}
/etc/firstorder/identity/{{ ternary "identity-token" "pool-token" (hasKey .Values.identity "workload") }}
{{- end -}}

{{- /* The sessions' namespace. The render fails where it is the release's own, in which the pool's
runner is, with the Secret that may prove the pool: the runner's rights, and what a Job may mount,
would then be in one namespace with them. */ -}}
{{- define "firstorder-pool.sessions.namespace" -}}
{{- if eq .Values.sessions.namespace .Release.Namespace -}}
{{- fail "`sessions.namespace` is the release's own namespace, in which the pool's runner is: name another, which the chart makes" -}}
{{- end -}}
{{- .Values.sessions.namespace -}}
{{- end -}}

{{- /* The values of the pool's sessions, as the one file that the program reads them from, of the
shape of `contracts/pool-sessions.json`. The rule of admission reads the same text, so what a Job is
made of and what one may be are made of one value each. What the chart was given none of is left
out, and never written as nothing: a cluster takes no empty runtime class. */ -}}
{{- define "firstorder-pool.sessions.values" -}}
{{- $kinds := dict -}}
{{- range $kind, $given := .Values.sessions.kinds -}}
{{- $values := pick $given.resources "cpu" "memory" "scratch" -}}
{{- $_ := set $values "account" (include "firstorder-pool.name" (dict "root" $ "part" $kind)) -}}
{{- $_ := set $values "secrets" $given.secrets -}}
{{- if $given.image -}}
{{- $_ := set $values "image" (include "firstorder-pool.image" (dict "Values" $given)) -}}
{{- end -}}
{{- if $given.writableRoot -}}
{{- $_ := set $values "writable_root" true -}}
{{- end -}}
{{- $_ := set $kinds $kind $values -}}
{{- end -}}
{{- $file := dict "image" (include "firstorder-pool.image" .) "kinds" $kinds -}}
{{- $_ := set $file "node_selector" .Values.sessions.nodeSelector -}}
{{- $_ := set $file "tolerations" .Values.sessions.tolerations -}}
{{- $_ := set $file "annotations" .Values.sessions.annotations -}}
{{- if .Values.sessions.runtimeClassName -}}
{{- $_ := set $file "runtime_class" .Values.sessions.runtimeClassName -}}
{{- end -}}
{{- toPrettyJson $file -}}
{{- end -}}

{{- /* The name of the policy that judges the `.part` of the sessions' namespace, and of its binding.
Both belong to the whole cluster, where a release's name alone may be another's too, in another
namespace: a cluster has one namespace of the sessions' name. */ -}}
{{- define "firstorder-pool.admission" -}}
{{- printf "%s.%s" (include "firstorder-pool.name" .) (include "firstorder-pool.sessions.namespace" .root) -}}
{{- end -}}

{{- /* The binding of that policy: it refuses, and does not only warn, in the sessions' namespace and
in no other. The cluster itself keeps that label on each namespace, with the namespace's name. */ -}}
{{- define "firstorder-pool.admission.binding" -}}
apiVersion: admissionregistration.k8s.io/v1
kind: ValidatingAdmissionPolicyBinding
metadata:
  name: {{ include "firstorder-pool.admission" . | quote }}
  labels:
    {{- include "firstorder-pool.labels" . | nindent 4 }}
spec:
  policyName: {{ include "firstorder-pool.admission" . | quote }}
  validationActions:
    - Deny
  matchResources:
    namespaceSelector:
      matchLabels:
        kubernetes.io/metadata.name: {{ include "firstorder-pool.sessions.namespace" .root | quote }}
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

{{- /* Ranges of addresses, from a list of them: each a range, but the ranges inside it that `except`
names. */ -}}
{{- define "firstorder-pool.network.ranges" -}}
{{- range $at, $range := . }}
{{- if $at }}{{ "\n" }}{{ end -}}
- ipBlock:
    cidr: {{ .cidr | quote }}
    {{- with .except }}
    except:
      {{- range . }}
      - {{ . | quote }}
      {{- end }}
    {{- end }}
{{- end }}
{{- end -}}
