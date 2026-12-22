"""UTF-8 localization table with runtime switching and fallback locale (supports Tamil)."""

from __future__ import annotations


class Localization:
    """Lightweight string localization manager supporting UTF-8 and multilingual text."""

    def __init__(self, default_locale: str = "en") -> None:
        self._default_locale = default_locale
        self._active_locale = default_locale
        self._tables: dict[str, dict[str, str]] = {}

    def register(self, locale: str, entries: dict[str, str]) -> None:
        table = self._tables.setdefault(locale, {})
        table.update(entries)

    def set_locale(self, locale: str) -> None:
        self._active_locale = locale

    @property
    def locale(self) -> str:
        return self._active_locale

    def tr(self, key: str, **kwargs: object) -> str:
        template = (
            self._tables.get(self._active_locale, {}).get(key)
            or self._tables.get(self._default_locale, {}).get(key)
            or key
        )
        return template.format(**kwargs) if kwargs else template
