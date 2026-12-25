#!/usr/bin/env python3
"""Mechanical reproduction of the frozen discovery source, with the missing
standard-library binding supplied exactly as recorded in the recovery receipt.
This does not change the selector, tokenizer or skeleton transform. Only run
against the exact authorized prior-exposed TRAIN source; never dev/test.
"""
import os, runpy, sys
from pathlib import Path
frozen=Path(__file__).with_name('discovery.py')
sys.argv[0]=str(frozen)
runpy.run_path(str(frozen),init_globals={'os':os},run_name='__main__')
