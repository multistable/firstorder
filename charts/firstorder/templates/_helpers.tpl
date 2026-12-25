{{- /*
SPDX-License-Identifier: Apache-2.0
*/ -}}

{{- /* The name of a part's objects: the release's, then the part's, and no other. A role of
the cloud is bound to a service account by its namespace and its name, so the names are not
values: `README.md` says so. Helm admits a release's name of 53 characters, so each name is
within the 63 that a Service's may have. */ -}}
{{- define "firstorder.name" -}}
{{- printf "%s-%s" .root.Release.Name .part -}}
{{- end -}}

{{- /* What picks a part's pods: the chart, the release and the part. */ -}}
{{- define "firstorder.selector" -}}
app.kubernetes.io/name: {{ .root.Chart.Name }}
app.kubernetes.io/instance: {{ .root.Release.Name }}
app.kubernetes.io/component: {{ .part }}
{{- end -}}

{{- define "firstorder.labels" -}}
{{ include "firstorder.selector" . }}
app.kubernetes.io/managed-by: {{ .root.Release.Service }}
helm.sh/chart: {{ printf "%s-%s" .root.Chart.Name .root.Chart.Version | replace "+" "_" }}
{{- end -}}

{{- /* The image, by its digest alone. */ -}}
{{- define "firstorder.image" -}}
{{- printf "%s@%s" .Values.image.repository .Values.image.digest -}}
{{- end -}}

{{- /* What a part's pod has alike, the `restricted` profile of the cluster's pod standards:
the image's own user, 65532, which is not root; the runtime's default system calls; and no
token of the cluster's API, which the program does not call. Kubernetes would otherwise give
the pod a variable for each Service of its namespace. */ -}}
{{- define "firstorder.pod" -}}
automountServiceAccountToken: false
enableServiceLinks: false
securityContext:
  runAsNonRoot: true
  runAsUser: 65532
  runAsGroup: 65532
  seccompProfile:
    type: RuntimeDefault
{{- end -}}

{{- /* What a part's container has alike: no way to more rights than its user has, no
capability, and a root that it cannot write, since the program writes no file. */ -}}
{{- define "firstorder.container" -}}
securityContext:
  allowPrivilegeEscalation: false
  readOnlyRootFilesystem: true
  capabilities:
    drop:
      - ALL
{{- end -}}
