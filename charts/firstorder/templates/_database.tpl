{{- /*
SPDX-License-Identifier: Apache-2.0
*/ -}}

{{- /* Where each pod that logs in finds the authority's certificate. */ -}}
{{- define "firstorder.database.authority" -}}
/etc/firstorder/database/authority.pem
{{- end -}}

{{- /* The arguments by which the program logs in to the database as one database role,
`.role`: the address as the values give it, with the database role's name as its user and the
path of the authority's certificate, which the address's `sslmode=verify-full` checks the
server's against; and, where the database role logs in by `token`, that it does. The address
holds no password, and a login by `password` is passed no word of it: the program finds the
password in the variable that `firstorder.database.env` gives. */ -}}
{{- define "firstorder.database.args" -}}
{{- $address := replace "://" (printf "://%s@" .role.name) .root.Values.database.address -}}
- --database
- {{ printf "%s&sslrootcert=%s" $address (include "firstorder.database.authority" .root) | quote }}
{{- if hasKey .role.login "token" }}
- --database-login
- token
{{- end }}
{{- end -}}

{{- /* What a workload is given in its environment to log in as its database role, `.role`: the
region, where the values give one, for which the program signs a login by `token`; and, for a login
by `password`, the one variable that the password is read from, from its Secret, which is no value
of the release. Nothing where there is neither. */ -}}
{{- define "firstorder.database.env" -}}
{{- $region := .root.Values.database.region -}}
{{- $password := .role.login.password -}}
{{- if or $region $password -}}
env:
{{- with $region }}
  - name: AWS_REGION
    value: {{ . | quote }}
{{- end }}
{{- with $password }}
  - name: PGPASSWORD
    valueFrom:
      secretKeyRef:
        name: {{ .secret | quote }}
        key: {{ .key | quote }}
{{- end }}
{{- end -}}
{{- end -}}

{{- /* Fails the render where two database roles are given one name, or read their passwords
from one key of one Secret, since each part then logs in as another's database role or is given
another's login: the front or the engine would log in as the migrations' database role, which
owns the tables, or one part as the other's. Renders nothing otherwise. */ -}}
{{- define "firstorder.database.own-logins" -}}
{{- $roles := .Values.database.roles -}}
{{- $parts := dict "migrations" "the job before a roll-out" "front" "the front" "engine" "the engine" -}}
{{- $named := dict -}}
{{- $read := dict -}}
{{- range $role := list "migrations" "front" "engine" -}}
{{- $name := (index $roles $role).name -}}
{{- if hasKey $named $name -}}
{{- $first := get $named $name -}}
{{- fail (printf "`database.roles.%s` and `database.roles.%s` name one database role, `%s`, so %s and %s would log in as one: each part logs in as its own database role" $first $role $name (get $parts $first) (get $parts $role)) -}}
{{- end -}}
{{- $_ := set $named $name $role -}}
{{- with (index $roles $role).login.password -}}
{{- $at := printf "%s %s" .secret .key -}}
{{- if hasKey $read $at -}}
{{- fail (printf "the database roles `%s` and `%s` read their passwords from one key, `%s`, of one Secret, `%s`: each part is given its own database role's login alone" (get $read $at) $role .key .secret) -}}
{{- end -}}
{{- $_ := set $read $at $role -}}
{{- end -}}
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
    name: {{ .Values.database.authority.configMap | quote }}
    items:
      - key: {{ .Values.database.authority.key | quote }}
        path: {{ include "firstorder.database.authority" . | base }}
{{- end -}}
