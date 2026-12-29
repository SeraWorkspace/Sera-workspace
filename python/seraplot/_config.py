import inspect
import json
import os
import warnings
from collections.abc import Iterator
from functools import lru_cache, singledispatchmethod
from pathlib import Path

from .seraplot import (
    __version__,
    _alias_add,
    _alias_list_json,
    _alias_remove,
    _alias_reset,
    _reset_config,
    config as _apply,
)

SUFFIX = ".json"


def home():
    return Path(os.path.expanduser("~")) / ".seraplot"


def default_path():
    return home() / "config.json"


def named_path(name):
    if not name or Path(name).name != name or name.startswith("."):
        raise ValueError(f"a config name is a plain word such as 'brand', got {name!r}")

    return home() / "configs" / f"{name}{SUFFIX}"


def locate(path, name):
    if path is not None and name is not None:
        raise TypeError("give either a path or a name, not both")

    if name is not None:
        return named_path(name)

    return default_path() if path is None else path


def names():
    folder = home() / "configs"

    return sorted(file.stem for file in folder.glob(f"*{SUFFIX}"))


@lru_cache(maxsize=1)
def known_settings():
    return frozenset(inspect.signature(_apply).parameters)


@lru_cache(maxsize=1)
def _aliases_json():
    return _alias_list_json()


def remarks(payload) -> Iterator[str]:
    saved = payload.get("seraplot")

    if saved not in (None, __version__):
        yield f"it was saved with SeraPlot {saved} and this is {__version__}: charts may differ"

    unknown = sorted(set(payload.get("visual", {})) - known_settings())

    if unknown:
        yield f"this version has no setting named {', '.join(unknown)}: ignored"


class Config:
    def __init__(self):
        self._state = {}

    def __call__(self, *args, **kwargs):
        result = _apply(*args, **kwargs)
        self._state.update(kwargs)

        return result

    @property
    def aliases(self):
        return json.loads(_aliases_json())

    @singledispatchmethod
    def add(self, spec, alias=None):
        raise TypeError(f"config.add() does not support {type(spec).__name__!r}")

    @add.register
    def _(self, spec: str, alias=None):
        return self.add_alias(spec, alias)

    @add.register
    def _(self, spec: dict, alias=None):
        return self.add_aliases(spec)

    def add_alias(self, method_name, alias):
        for name in [alias] if isinstance(alias, str) else alias:
            _alias_add(method_name, name)

        _aliases_json.cache_clear()

        return self

    def add_aliases(self, mapping):
        for method_name, alias in dict(mapping).items():
            self.add_alias(method_name, alias)

        return self

    def remove_alias(self, method_name, alias):
        _alias_remove(method_name, alias)
        _aliases_json.cache_clear()

        return self

    def reset(self):
        _alias_reset()
        _aliases_json.cache_clear()

        return self

    def reset_settings(self):
        _reset_config()
        self._state.clear()

    def save(self, path=None, name=None):
        target = locate(path, name)
        payload = {
            "seraplot": __version__,
            "visual": self._state,
            "aliases": self.aliases,
        }
        text = json.dumps(payload, indent=2)

        os.makedirs(os.path.dirname(target) or ".", exist_ok=True)
        Path(target).write_text(text, encoding="utf-8")

        return str(target)

    def load(self, path=None, name=None):
        target = locate(path, name)

        try:
            payload = json.loads(Path(target).read_text(encoding="utf-8"))
        except FileNotFoundError:
            return False

        for remark in remarks(payload):
            warnings.warn(f"{target}: {remark}", stacklevel=3)

        self.apply(payload)

        return True

    def apply(self, payload):
        visual = {
            key: value
            for key, value in payload.get("visual", {}).items()
            if key in known_settings()
        }

        if visual:
            self(**visual)

        self.add_aliases(payload.get("aliases", {}))

    def restore(self):
        try:
            payload = json.loads(default_path().read_text(encoding="utf-8"))
            self.apply(payload)
        except FileNotFoundError:
            return
        except (OSError, ValueError, TypeError, AttributeError) as error:
            warnings.warn(f"{default_path()} was not loaded: {error}", stacklevel=3)


config = Config()


def save_config(path=None, name=None):
    return config.save(path, name)


def load_config(path=None, name=None):
    return config.load(path, name)


def list_configs():
    return names()


def reset_config():
    config.reset_settings()
