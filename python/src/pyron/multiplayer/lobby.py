"""Multiplayer lobby, member ready states, and chat history."""

from __future__ import annotations

from dataclasses import dataclass, field


@dataclass(slots=True)
class LobbyMember:
    player_id: int
    name: str
    color: tuple[int, int, int, int] = (255, 255, 255, 255)
    ready: bool = False


@dataclass(slots=True, frozen=True)
class ChatMessage:
    sender_id: int
    sender_name: str
    text: str


@dataclass
class Lobby:
    """Tracks players, ready states, and chat messages before starting a match."""

    name: str = "PYRON Lobby"
    max_players: int = 8
    members: dict[int, LobbyMember] = field(default_factory=dict)
    messages: list[ChatMessage] = field(default_factory=list)
    started: bool = False

    def join(
        self,
        player_id: int,
        name: str,
        color: tuple[int, int, int, int] = (255, 255, 255, 255),
    ) -> bool:
        if player_id in self.members:
            return True
        if len(self.members) >= self.max_players:
            return False
        self.members[player_id] = LobbyMember(player_id=player_id, name=name, color=color)
        return True

    def leave(self, player_id: int) -> None:
        self.members.pop(player_id, None)

    def set_ready(self, player_id: int, ready: bool) -> None:
        if player_id in self.members:
            self.members[player_id].ready = ready

    def all_ready(self) -> bool:
        return bool(self.members) and all(m.ready for m in self.members.values())

    def send_chat(self, sender_id: int, text: str) -> ChatMessage | None:
        member = self.members.get(sender_id)
        if member is None or not text.strip():
            return None
        msg = ChatMessage(sender_id=sender_id, sender_name=member.name, text=text.strip())
        self.messages.append(msg)
        return msg

    def start_match(self) -> bool:
        if not self.all_ready():
            return False
        self.started = True
        return True
