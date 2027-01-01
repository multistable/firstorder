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

{{- /* What a part's pods keep apart: no two of the same roll-out on one node, where the
cluster has a node for each, so that a node taken away takes one pod of the part at most. A
node whose taints the pods do not tolerate is not counted. */ -}}
{{- define "firstorder.spread" -}}
topologySpreadConstraints:
  - maxSkew: 1
    topologyKey: kubernetes.io/hostname
    whenUnsatisfiable: DoNotSchedule
    nodeTaintsPolicy: Honor
    labelSelector:
      matchLabels:
        {{- include "firstorder.selector" . | nindent 8 }}
    matchLabelKeys:
      - pod-template-hash
{{- end -}}

{{- /* What a part's container asks for, from its `resources`: its memory is both what it
asks for and its limit, and each quantity is quoted, so that one such as `1` stays the string
that Kubernetes reads. */ -}}
{{- define "firstorder.resources" -}}
resources:
  requests:
    cpu: {{ .cpu | quote }}
    memory: {{ .memory | quote }}
  limits:
    memory: {{ .memory | quote }}
{{- end -}}

{{- /* The folder of the secrets that a part is given as files, each of which the program is told,
and the mount of the one volume, `secrets`, that holds them. */ -}}
{{- define "firstorder.secrets" -}}
/etc/firstorder/secrets
{{- end -}}

{{- define "firstorder.secret.mount" -}}
- name: secrets
  mountPath: {{ include "firstorder.secrets" . }}
  readOnly: true
{{- end -}}

{{- /* That volume, made of the keys and the secrets that one part alone is given: a list, each with
its value, `.ref`, one key of a Secret that exists, and the file that it is given as, `.name`; one
whose value is not given is passed over. The program reads a key that it signs with from a file of
root's only where root alone writes it, and one group alone may read it beside root. So each file's
mode is 0440, written as the decimal 288, since readers of YAML differ on a number that opens with
0; and the pod names its own group as `fsGroup`. */ -}}
{{- define "firstorder.secrets.volume" -}}
- name: secrets
  projected:
    defaultMode: 288
    sources:
      {{- range $file := . }}
      {{- with $file.ref }}
      - secret:
          name: {{ .secret | quote }}
          items:
            - key: {{ .key | quote }}
              path: {{ $file.name }}
      {{- end }}
      {{- end }}
{{- end -}}

{{- /* Fails the render where a key or a secret of a part's names the key of a Secret that another
value names too, since one workload would then be given what another holds, or one key for two
things. A value that is not given names none, and is passed over. Where two database roles share
one, `firstorder.database.own-logins` says so. */ -}}
{{- define "firstorder.secrets.own" -}}
{{- $roles := .Values.database.roles -}}
{{- $given := list
  (list "database.roles.migrations.login.password" $roles.migrations.login.password)
  (list "database.roles.front.login.password" $roles.front.login.password)
  (list "database.roles.engine.login.password" $roles.engine.login.password)
  (list "front.signingKey" .Values.front.signingKey)
  (list "front.checkingKey" .Values.front.checkingKey)
  (list "front.deliverySecret" .Values.front.deliverySecret)
  (list "engine.orderSigningKey" .Values.engine.orderSigningKey)
  (list "engine.clientSecret" .Values.engine.clientSecret) -}}
{{- range $at, $later := $given -}}
{{- $ref := index $later 1 -}}
{{- if and $ref (ge $at 3) -}}
{{- range $earlier := slice $given 0 $at -}}
{{- with index $earlier 1 -}}
{{- if and (eq .secret $ref.secret) (eq .key $ref.key) -}}
{{- fail (printf "`%s` and `%s` name one key, `%s`, of one Secret, `%s`: each key is given for one thing, to the one workload that holds it" (index $earlier 0) (index $later 0) .key .secret) -}}
{{- end -}}
{{- end -}}
{{- end -}}
{{- end -}}
{{- end -}}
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
