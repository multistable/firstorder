{{- /*
SPDX-License-Identifier: Apache-2.0
*/ -}}

{{- /* Where each pod that logs in finds the authority's certificate. */ -}}
{{- define "firstorder.database.authority" -}}
/etc/firstorder/database/authority.pem
{{- end -}}

{{- /* The arguments by which the program logs in to the database as one role, `.role`: the
address as the values give it, with the role's name as its user and the path of the
authority's certificate, which the address's `sslmode=verify-full` checks the server's
against; then the login's form, `password` or `token`. The address holds no password. */ -}}
{{- define "firstorder.database.args" -}}
{{- $address := replace "://" (printf "://%s@" .role.name) .root.Values.database.address -}}
- --database
- {{ printf "%s&sslrootcert=%s" $address (include "firstorder.database.authority" .root) | quote }}
- --database-login
- {{ ternary "password" "token" (hasKey .role.login "password") }}
{{- end -}}

{{- /* A login by `password`: the one variable that the role's password is read from, from
its Secret, which is no value of the release. A login by `token` has none. */ -}}
{{- define "firstorder.database.env" -}}
{{- with .login.password -}}
env:
  - name: PGPASSWORD
    valueFrom:
      secretKeyRef:
        name: {{ .secret }}
        key: {{ .key }}
{{- end -}}
{{- end -}}

{{- /* The authority's certificate, mounted where `firstorder.database.authority` says. */ -}}
{{- define "firstorder.database.mount" -}}
- name: database-authority
  mountPath: {{ include "firstorder.database.authority" . | dir }}
  readOnly: true
{{- end -}}

{{- define "firstorder.database.volume" -}}
- name: database-authority
  configMap:
    name: {{ .Values.database.authority.configMap }}
    items:
      - key: {{ .Values.database.authority.key }}
        path: {{ include "firstorder.database.authority" . | base }}
{{- end -}}
