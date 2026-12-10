{{/* SPDX-License-Identifier: Apache-2.0 */}}

{{- define "score-it.name" -}}
{{- .Chart.Name | trunc 63 | trimSuffix "-" -}}
{{- end -}}

{{- define "score-it.fullname" -}}
{{- if contains .Chart.Name .Release.Name -}}
{{- .Release.Name | trunc 63 | trimSuffix "-" -}}
{{- else -}}
{{- printf "%s-%s" .Release.Name .Chart.Name | trunc 63 | trimSuffix "-" -}}
{{- end -}}
{{- end -}}

{{- define "score-it.dbName" -}}
{{- printf "%s-db" (include "score-it.fullname" .) | trunc 63 | trimSuffix "-" -}}
{{- end -}}

{{- define "score-it.labels" -}}
helm.sh/chart: {{ printf "%s-%s" .Chart.Name .Chart.Version | replace "+" "_" }}
app.kubernetes.io/name: {{ include "score-it.name" . }}
app.kubernetes.io/instance: {{ .Release.Name }}
app.kubernetes.io/version: {{ .Chart.AppVersion | quote }}
app.kubernetes.io/managed-by: {{ .Release.Service }}
{{- end -}}

{{- define "score-it.selectorLabels" -}}
app.kubernetes.io/name: {{ include "score-it.name" . }}
app.kubernetes.io/instance: {{ .Release.Name }}
app.kubernetes.io/component: web
{{- end -}}

{{- define "score-it.dbSelectorLabels" -}}
app.kubernetes.io/name: {{ include "score-it.name" . }}
app.kubernetes.io/instance: {{ .Release.Name }}
app.kubernetes.io/component: database
{{- end -}}

{{- define "score-it.serviceAccountName" -}}
{{- if .Values.serviceAccount.create -}}
{{- default (include "score-it.fullname" .) .Values.serviceAccount.name -}}
{{- else -}}
{{- default "default" .Values.serviceAccount.name -}}
{{- end -}}
{{- end -}}

{{/* "true" when deploying to OpenShift. */}}
{{- define "score-it.isOpenShift" -}}
{{- if eq (toString .Values.openshift) "auto" -}}
{{- if .Capabilities.APIVersions.Has "route.openshift.io/v1" -}}true{{- end -}}
{{- else if eq (toString .Values.openshift) "true" -}}true{{- end -}}
{{- end -}}

{{/*
Pod security context compatible with the "restricted" Pod Security Standard
(Kubernetes, K3s, RKE2) and with OpenShift's restricted-v2 SCC: OpenShift
picks the user and group itself, so they are only set elsewhere.
*/}}
{{- define "score-it.podSecurityContext" -}}
{{- $ctx := dict "runAsNonRoot" true "seccompProfile" (dict "type" "RuntimeDefault") -}}
{{- if and (not (include "score-it.isOpenShift" .root)) .uid -}}
{{- $_ := set $ctx "runAsUser" .uid -}}
{{- $_ := set $ctx "runAsGroup" .uid -}}
{{- $_ := set $ctx "fsGroup" .uid -}}
{{- end -}}
{{- toYaml (mergeOverwrite $ctx .override) -}}
{{- end -}}

{{- define "score-it.containerSecurityContext" -}}
{{- $ctx := dict "allowPrivilegeEscalation" false "readOnlyRootFilesystem" true "capabilities" (dict "drop" (list "ALL")) -}}
{{- toYaml (mergeOverwrite $ctx .) -}}
{{- end -}}

{{- define "score-it.dbSecretName" -}}
{{- if .Values.postgresql.enabled -}}
{{- default (include "score-it.dbName" .) .Values.postgresql.auth.existingSecret -}}
{{- else -}}
{{- default (printf "%s-external-db" (include "score-it.fullname" .)) .Values.externalDatabase.existingSecret -}}
{{- end -}}
{{- end -}}

{{- define "score-it.image" -}}
{{- printf "%s:%s" .Values.image.repository (default .Chart.AppVersion .Values.image.tag) -}}
{{- end -}}
