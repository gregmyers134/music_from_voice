#!/usr/bin/env bash
# Usage: fetch_data.sh DATA_DIR   (run from the experiments directory, after `uv sync`)
set -euo pipefail
D="$1"; mkdir -p "$D/vocadito" "$D/avp" "$D/vocalset"
# vocadito: solo singing with note labels. Zenodo 5578807, CC BY 4.0.
curl -sSL -o "$D/vocadito/vocadito.zip" "https://zenodo.org/api/records/5578807/files/vocadito.zip/content"
(cd "$D/vocadito" && unzip -q -o vocadito.zip)
# AVP: amateur vocal percussion with onset and class labels. Zenodo 5036529, CC BY 4.0.
curl -sSL -o "$D/avp/AVP_Dataset.zip" "https://zenodo.org/api/records/5036529/files/AVP_Dataset.zip/content"
(cd "$D/avp" && unzip -q -o AVP_Dataset.zip)
# VocalSet: sung vowels. Zenodo 10200775, CC BY 4.0. Only the a/i/u files are fetched.
.venv/bin/python -I fetch_vocalset_subset.py "$D/vocalset"
