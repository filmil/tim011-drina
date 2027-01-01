# SPDX-License-Identifier: Apache-2.0

"""Builds programs for the HD64180 from C and assembly, with SDCC."""

_SDCC = "@sdcc//:bin/sdcc"
_SDAS = "@sdcc//:bin/sdasz80"
_SDLD = "@sdcc//:bin/sdldz80"
_LIB = "@sdcc//:share/sdcc/lib/z180/z180.lib"

def _stem(path):
    return path.split("/")[-1].split(":")[-1].rsplit(".", 1)[0]

def z80_bin(name, asm_srcs, base, top, code, c_srcs = [], hdrs = [], **kwargs):
    """A memory image, `name`.bin, and the linker's map, `name`.map.

    Args:
      name: the program name.
      asm_srcs: assembly sources for sdasz80. The first one fixes the order
        of the areas and starts at `base`.
      base: where the image begins, in hexadecimal, such as "0100".
      top: no byte may lie at this address or above, in hexadecimal.
      code: where the area _CODE begins, such as "0x104".
      c_srcs: C sources for sdcc.
      hdrs: headers the C sources include; they are put next to each source.
      **kwargs: passed to the final rule.
    """
    rels = []
    for src in asm_srcs:
        stem = _stem(src)
        native.genrule(
            name = "{}_{}_rel".format(name, stem),
            srcs = [src],
            outs = ["{}_obj/{}.rel".format(name, stem), "{}_obj/{}.lst".format(name, stem)],
            cmd = " ".join([
                "D=$(RULEDIR)/{}_obj && mkdir -p $$D &&".format(name),
                "cp $(execpath {}) $$D/{}.s &&".format(src, stem),
                "$(execpath {}) -plosgffw $$D/{s}.rel $$D/{s}.s".format(_SDAS, s = stem),
            ]),
            tools = [_SDAS],
        )
        rels.append(":{}_obj/{}.rel".format(name, stem))
    for src in c_srcs:
        stem = _stem(src)
        native.genrule(
            name = "{}_{}_crel".format(name, stem),
            srcs = [src] + hdrs,
            outs = ["{}_obj/{}.rel".format(name, stem)],
            cmd = " ".join(
                ["D=$(RULEDIR)/{}_obj/{}_c && mkdir -p $$D &&".format(name, stem)] +
                ["cp $(execpath {}) $$D/{}.c &&".format(src, stem)] +
                ["cp $(execpath {}) $$D/ &&".format(h) for h in hdrs] +
                [
                    "$(execpath {}) -mz180 --opt-code-speed -c $$D/{s}.c -o $$D/{s}.rel &&".format(_SDCC, s = stem),
                    "cp $$D/{}.rel $@".format(stem),
                ],
            ),
            tools = [_SDCC, "@sdcc//:tools"],
        )
        rels.append(":{}_obj/{}.rel".format(name, stem))

    # The linker places the areas one after the other in the order in which
    # the first source names them.
    native.genrule(
        name = name + "_ihx",
        srcs = rels + [_LIB],
        outs = [name + ".ihx", name + ".map"],
        cmd = " ".join([
            "$(execpath {})".format(_SDLD),
            "-n -m -w -i",
            "-b _CODE={}".format(code),
            "-k $$(dirname $(execpath {}))".format(_LIB),
            "-l z180",
            "$(execpath {}.ihx)".format(name),
            " ".join(["$(execpath {})".format(r) for r in rels]),
        ]),
        tools = [_SDLD],
    )
    native.genrule(
        name = name,
        srcs = [name + ".ihx"],
        outs = [name + ".bin"],
        cmd = "$(execpath //tools:ihx2bin) $< $@ {} {}".format(base, top),
        tools = ["//tools:ihx2bin"],
        **kwargs,
    )
