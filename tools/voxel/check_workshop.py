"""Exercise invalid inputs without touching the published models or art."""
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
import runpy
import sys
import tempfile
from unittest.mock import patch

import capture
import preview
import stage
from voxels import load_model, Palette


def reject(fn, *args):
    try:
        fn(*args)
    except ValueError:
        return
    raise AssertionError(args)


def tests(base):
    source=base/"fixture.txt"
    ink=Palette()
    start="model chip\npart body\nsize 2 3 2\nlayer "
    for fragment in ["2-1\nyy\nww","3\nyy\nww","0-3\nyy\nww","0-1-2\nyy\nww",
                     "0\nyy","0","0\nyy\nww\nparent body","0\nyy\nww\nparent missing"]:
        source.write_text(start+fragment+"\n",encoding="utf-8")
        reject(load_model,str(source),ink)
    source.write_text(start+"0-2\nyy\nww\n",encoding="utf-8")
    assert load_model(str(source),ink).count()==12
    for n in ("orchard_4","orchard_12","orchard_"):
        reject(stage.stage,n)
    script=str(Path(__file__).with_name("covers.py"))
    target=base/"protected.rgb"
    expected=b"untouched"
    target.write_bytes(expected)
    for argv in [["panel","reel","-o",str(target)],["panel"],["reel"],["letters","-o",str(target)]]:
        with patch.object(sys,"argv",[script,*argv]), redirect_stderr(StringIO()):
            try:
                runpy.run_path(script,run_name="__main__")
            except SystemExit as ex:
                assert ex.code==2
            else:
                raise AssertionError(argv)
    for tool in (capture,preview):
        reject(tool.reel,["rock"],target)
        reject(tool.reel,["post","rock"],target)
        assert target.read_bytes()==expected
        # A short idle excerpt renders through the real blind export path.
        clip=tool.clips("post")["idle"]
        with patch.object(clip,"length",2), patch.object(tool,"clips",return_value={"idle":clip}), \
             patch.object(tool,"font",side_effect=AssertionError("unexpected caption")), \
             redirect_stdout(StringIO()):
            tool.reel(["post"],base/"test.rgb",blind=True)
        assert (base/"test.rgb").stat().st_size>0
    print("Layer ranges, EOF, parents, stage numbers, CLI guards and both blind exports OK")


if __name__=="__main__":
    with tempfile.TemporaryDirectory() as folder:
        tests(Path(folder))
