#!/usr/bin/env bash

documentation=(
  ':(exclude)docs'
  ':(exclude)*.md'
  ':(exclude)tests/docs'
  ':(exclude)tools/docs_*'
  ':(exclude)tools/seo_*'
)

engine=true

if [ "$GITHUB_EVENT_NAME" = pull_request ] \
  && git diff --quiet HEAD^1 HEAD -- . "${documentation[@]}" \
  && git diff --quiet HEAD^1 HEAD -- docs/gen; then
  engine=false
  echo "::notice::Only documentation changed, the engine is the one main already checked"
fi

echo "engine=$engine" >> "$GITHUB_OUTPUT"
