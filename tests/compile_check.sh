#!/usr/bin/env bash
#
# Compile every source file in this repository to catch breakage early.
# Run from anywhere: the repository root is derived from this script's location.
#
# Exit status: 0 if every checked file compiles, 1 if any file failed.

set -uo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)" || exit 1
cd -- "$ROOT_DIR" || exit 1

CXX="${CXX:-g++}"
CC="${CC:-gcc}"
RUSTC="${RUSTC:-rustc}"
PYTHON="${PYTHON:-python3}"
KOTLINC="${KOTLINC:-kotlinc}"

CXX_STD="${CXX_STD:-c++2a}"
C_STD="${C_STD:-c11}"
RUST_EDITION="${RUST_EDITION:-2021}"

BUILD_DIR="$(mktemp -d "${TMPDIR:-/tmp}/compile-check.XXXXXX")" || exit 1
cleanup() { rm -rf -- "$BUILD_DIR"; }
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Keep python bytecode out of the working tree.
export PYTHONPYCACHEPREFIX="$BUILD_DIR/pycache"

checked=0
skipped=0
failures=0
index=0

fail() { printf 'FAIL: %s\n' "$*" >&2; failures=$((failures + 1)); }
have() { command -v "$1" >/dev/null 2>&1; }

echo "Repository: $ROOT_DIR"

while IFS= read -r -d '' file; do
	index=$((index + 1))
	out="$BUILD_DIR/out.$index"
	# Build artifacts left in the tree (e.g. a.out): skip instead of failing.
	if have file && file -b -- "$file" | grep -q '^ELF'; then
		echo "Skipping $file (compiled binary)"
		skipped=$((skipped + 1))
		continue
	fi

	case "$file" in
	*.skiptests)
		echo "Skipping $file (marked .skiptests)"
		skipped=$((skipped + 1))
		;;
	*.cpp|*.cc|*.cxx)
		checked=$((checked + 1))
		echo "Compiling $file"
		if ! have "$CXX"; then
			fail "$file (compiler not found: $CXX)"
			continue
		fi
		"$CXX" -std="$CXX_STD" -o "$out" "$file" || fail "$file"
		;;
	*.c)
		checked=$((checked + 1))
		echo "Compiling $file"
		if ! have "$CC"; then
			fail "$file (compiler not found: $CC)"
			continue
		fi
		"$CC" -std="$C_STD" -o "$out" "$file" || fail "$file"
		;;
	*.rs)
		checked=$((checked + 1))
		echo "Compiling $file"
		if ! have "$RUSTC"; then
			fail "$file (compiler not found: $RUSTC)"
			continue
		fi
		"$RUSTC" --edition "$RUST_EDITION" -Awarnings -o "$out" "$file" || fail "$file"
		;;
	*.py)
		checked=$((checked + 1))
		echo "Checking $file"
		if ! have "$PYTHON"; then
			fail "$file (interpreter not found: $PYTHON)"
			continue
		fi
		"$PYTHON" -c 'import sys, py_compile
for path in sys.argv[1:]:
    py_compile.compile(path, doraise=True)' "$file" || fail "$file"
		;;
	*.kt)
		if have "$KOTLINC"; then
			checked=$((checked + 1))
			echo "Compiling $file"
			"$KOTLINC" "$file" -include-runtime -d "$out.jar" >/dev/null || fail "$file"
		else
			echo "Skipping $file (kotlinc not found)"
			skipped=$((skipped + 1))
		fi
		;;
	*.md|*.toml|*.lock|*.sh|*.yaml|*.yml|*.json|*.txt|Makefile|*/Makefile)
		echo "Skipping $file (not a compilable source)"
		skipped=$((skipped + 1))
		;;
	*)
		fail "$file (unknown file type)"
		;;
	esac
done < <(
	find . \
		\( -name .git -o -name target -o -name __pycache__ -o -name node_modules \) -prune -o \
		-type f ! -path '*/.*' ! -name '.*' \
		-print0
)

echo
echo "Checked: $checked, skipped: $skipped, failed: $failures"
if ((failures > 0)); then
	echo "Compilation check failed." >&2
	exit 1
fi
echo "Compilation check passed."
