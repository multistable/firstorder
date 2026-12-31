{{- /*
SPDX-License-Identifier: Apache-2.0
*/ -}}

{{- /* Pods of the cluster, one of `network`'s peers: in a namespace that carries every label of
`namespace`, a pod that carries every label of `pods`. The schema takes one label of each at
least, since a selector of none selects every namespace, or every pod. */ -}}
{{- define "firstorder.network.peer" -}}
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
{{- define "firstorder.network.ranges" -}}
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

{{- /* What each part reaches of the database and of the resolver, and the job before a roll-out
alike: the database's ranges, at the port of its address, 5432 where the address names none, and
the cluster's resolver of names. */ -}}
{{- define "firstorder.network.database" -}}
{{- $port := regexFind ":[0-9]+/" .Values.database.address | trimAll ":/" | default "5432" -}}
- to:
    {{- range .Values.network.database }}
    - ipBlock:
        cidr: {{ . | quote }}
    {{- end }}
  ports:
    - port: {{ $port | atoi }}
      protocol: TCP
- to:
    {{- include "firstorder.network.peer" .Values.network.resolver | nindent 4 }}
  ports:
    - port: 53
      protocol: UDP
    - port: 53
      protocol: TCP
{{- end -}}

{{- /* The one address at which EKS Pod Identity hands a pod the cloud role of its own service
account, which each part reaches, and the job before a roll-out alike, since a login by `token` is
signed with that role. It is no value, since it has one answer. It is not the node's metadata
address, which hands out the node's role. */ -}}
{{- define "firstorder.network.cloud-role" -}}
- to:
    - ipBlock:
        cidr: 169.254.170.23/32
  ports:
    - port: 80
      protocol: TCP
{{- end -}}

{{- /* Fails the render where what scrapes the front's metrics selects every pod of the way in,
since the way in would then reach the port of its metrics: where each label that `network.metrics`
names, of the namespace and of the pods, is one of `network.wayIn`'s. */ -}}
{{- define "firstorder.network.metrics-apart" -}}
{{- $in := .Values.network.wayIn -}}
{{- $scrape := .Values.network.metrics -}}
{{- $within := true -}}
{{- range $side := list "namespace" "pods" -}}
{{- $all := index $in $side -}}
{{- range $label, $value := index $scrape $side -}}
{{- if not (and (hasKey $all $label) (eq (index $all $label) $value)) -}}
{{- $within = false -}}
{{- end -}}
{{- end -}}
{{- end -}}
{{- if $within -}}
{{- fail "`network.metrics` selects every pod of `network.wayIn`, so the way in would reach the front's metrics: name what scrapes them by a label that the way in's pods do not carry" -}}
{{- end -}}
{{- end -}}
