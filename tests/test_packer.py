# SPDX-License-Identifier: (Apache-2.0 OR MIT)

import pytest

import ormsgpack


def test_packer() -> None:
    packer = ormsgpack.Packer()
    values = [
        None,
        True,
        1.1,
        1,
        b"bytes",
        "text",
        {"a": "b"},
        [1, 2],
    ]
    packed_values = [ormsgpack.packb(value) for value in values]

    for value, packed_value in zip(values, packed_values, strict=True):
        assert packer.pack(value) == len(packed_value)
    packed = packer.flush()
    assert packed == b"".join(packed_value for packed_value in packed_values)

    assert packer.flush() == b""

    for value, packed_value in zip(values, packed_values, strict=True):
        assert packer.pack(value) == len(packed_value)
    packed = packer.flush()
    assert packed == b"".join(packed_value for packed_value in packed_values)


def test_packer_error_discards_buffer() -> None:
    packer = ormsgpack.Packer()
    packer.pack(False)
    with pytest.raises(ormsgpack.MsgpackEncodeError):
        packer.pack(object())
    assert packer.flush() == b""
    packer.pack(True)
    assert packer.flush() == ormsgpack.packb(True)


def test_packer_invalid_option() -> None:
    packer = ormsgpack.Packer()
    packer.pack(False)
    with pytest.raises(ormsgpack.MsgpackEncodeError):
        packer.pack(None, option=-1)
    assert packer.flush() == ormsgpack.packb(False)


def test_packer_invalid_default() -> None:
    packer = ormsgpack.Packer()
    packer.pack(False)
    with pytest.raises(TypeError, match="default must be a callable"):
        packer.pack(None, default=1)  # type: ignore[arg-type]
    assert packer.flush() == ormsgpack.packb(False)


def test_packer_reentrant_access() -> None:
    def default(obj: object) -> object:
        with pytest.raises(RuntimeError):
            packer.pack(None)
        with pytest.raises(RuntimeError):
            packer.flush()
        return None

    packer = ormsgpack.Packer()
    packer.pack([1, object()], default=default)
    assert packer.flush() == ormsgpack.packb([1, None])
