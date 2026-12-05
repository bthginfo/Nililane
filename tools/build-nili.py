#!/usr/bin/env python3
"""Sculpts Nili from scratch and writes assets/models/hippo.glb.

Body, head, ears and limbs are modelled as blended rounded shapes and turned into
meshes with painted vertex colours. Her linen tunic and scarf come unchanged from
tools/nili-outfit.glb. Needs numpy and scikit-image.

The first four meshes are her limbs (arm left, arm right, leg left, leg right),
modelled around their joints; the game loads them by index and swings them itself.
"""
import json
import struct
import sys
from pathlib import Path

import numpy as np
from skimage.measure import marching_cubes

ROOT = Path(__file__).resolve().parent
OUT = ROOT.parent / "assets/models/hippo.glb"


def srgb(r, g, b):
    c = np.array([r, g, b], dtype=np.float64) / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


LAVENDER = srgb(178, 152, 216)
LAVENDER_DEEP = srgb(158, 132, 200)
BELLY = srgb(222, 204, 236)
PINK = srgb(240, 178, 196)
JAW = srgb(246, 204, 212)
BLUSH = srgb(246, 150, 172)
INNER_EAR = srgb(244, 158, 180)
DARK = srgb(112, 70, 104)
NAIL = srgb(250, 232, 222)
SHOULDER = (0.405, 0.89, 0.03)
HIP = (0.204, 0.44, 0.0)


def ell(p, c, r):
    """Roughly the distance to an ellipsoid; exact on its surface."""
    q = (p - np.array(c)) / np.array(r)
    return (np.linalg.norm(q, axis=-1) - 1.0) * min(r)


def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0.0, 1.0)
    return b + (a - b) * h - k * h * (1.0 - h)


def smax(a, b, k):
    return -smin(-a, -b, k)


def step(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def mix(a, b, t):
    return a + (b - a) * t[..., None]


def sculpt(field, colour, lo, hi, cell):
    """Meshes `field` = 0 inside the box and paints it with `colour`."""
    axes = [np.arange(lo[i], hi[i] + cell, cell) for i in range(3)]
    grid = np.stack(np.meshgrid(*axes, indexing="ij"), axis=-1)
    verts, faces, _, _ = marching_cubes(field(grid), level=0.0, spacing=(cell,) * 3)
    verts = verts + np.array(lo)
    # Normals from the field itself are smoother than those of the triangles.
    e = cell * 0.5
    normals = np.stack(
        [field(verts + d) - field(verts - d) for d in np.eye(3) * e], axis=-1
    )
    normals /= np.linalg.norm(normals, axis=-1, keepdims=True) + 1e-9
    a, b, c = (verts[faces[:, i]] for i in range(3))
    facing = np.einsum("ij,ij->i", np.cross(b - a, c - a), normals[faces[:, 0]])
    faces = np.where(facing[:, None] < 0, faces[:, ::-1], faces)
    return verts, normals, colour(verts), faces


def head_parts(p):
    cranium = ell(p, (0, 1.27, 0.05), (0.42, 0.33, 0.33))
    muzzle = ell(p, (0, 1.13, 0.34), (0.37, 0.205, 0.27))
    jaw = ell(p, (0, 1.035, 0.22), (0.31, 0.125, 0.25))
    side = np.where(p[..., 0] < 0, -1.0, 1.0)
    mirrored = p * np.array([1, 1, 1.0])
    mirrored[..., 0] = np.abs(p[..., 0])
    brow = ell(mirrored, (0.2, 1.455, 0.19), (0.105, 0.105, 0.105))
    nose = ell(mirrored, (0.165, 1.235, 0.50), (0.078, 0.07, 0.075))
    return cranium, muzzle, jaw, brow, nose, mirrored, side


def head_solid(p):
    cranium, muzzle, jaw, brow, nose, _, _ = head_parts(p)
    d = smin(cranium, muzzle, 0.07)
    d = smin(d, jaw, 0.05)
    d = smin(d, brow, 0.05)
    return smin(d, nose, 0.04)


def mouth(p, solid):
    """The smile: a groove along the front of the muzzle, turned up at its ends."""
    x = np.clip(p[..., 0], -0.29, 0.29)
    line = 1.058 + 0.06 * (x / 0.29) ** 2
    across = np.hypot(p[..., 0] - x, p[..., 1] - line) - 0.015
    return np.maximum(np.maximum(across, -solid - 0.028), 0.2 - p[..., 2])


def nostrils(mirrored):
    return ell(mirrored, (0.165, 1.268, 0.568), (0.036, 0.022, 0.03))


def head(p):
    solid = head_solid(p)
    mirrored = p.copy()
    mirrored[..., 0] = np.abs(p[..., 0])
    d = smax(solid, -mouth(p, solid), 0.008)
    return smax(d, -nostrils(mirrored), 0.01)


def head_colour(p):
    cranium, muzzle, jaw, _, _, mirrored, _ = head_parts(p)
    solid = head_solid(p)
    colour = np.broadcast_to(LAVENDER, p.shape).copy()
    # Darker on the back of the head, so the face reads as the bright side.
    colour = mix(colour, np.broadcast_to(LAVENDER_DEEP, p.shape), step(-p[..., 2], 0.0, 0.3))
    colour = mix(colour, np.broadcast_to(PINK, p.shape), step(cranium - muzzle, -0.03, 0.05))
    low = step(muzzle - jaw, -0.02, 0.04) * step(cranium - jaw, -0.03, 0.05)
    colour = mix(colour, np.broadcast_to(JAW, p.shape), low)
    cheek = np.exp(-np.sum((mirrored - np.array([0.335, 1.25, 0.2])) ** 2, axis=-1) / 0.0042)
    colour = mix(colour, np.broadcast_to(BLUSH, p.shape), cheek * 0.75)
    for at in ((0.25, 1.21, 0.545), (0.3, 1.17, 0.52), (0.215, 1.165, 0.575)):
        dot = np.linalg.norm(mirrored - np.array(at), axis=-1)
        colour = mix(colour, np.broadcast_to(DARK, p.shape), (1.0 - step(dot, 0.009, 0.016)) * 0.55)
    carved = np.minimum(mouth(p, solid), nostrils(mirrored))
    return mix(colour, np.broadcast_to(DARK, p.shape), 1.0 - step(carved, -0.004, 0.006))


def body(p):
    belly = ell(p, (0, 0.71, -0.03), (0.40, 0.36, 0.31))
    chest = ell(p, (0, 0.94, -0.02), (0.35, 0.27, 0.27))
    return smin(belly, chest, 0.08)


def body_colour(p):
    colour = np.broadcast_to(LAVENDER, p.shape).copy()
    oval = (p[..., 0] / 0.27) ** 2 + ((p[..., 1] - 0.72) / 0.29) ** 2
    patch = (1.0 - step(oval, 0.75, 1.05)) * step(p[..., 2], 0.0, 0.1)
    colour = mix(colour, np.broadcast_to(BELLY, p.shape), patch)
    return mix(colour, np.broadcast_to(LAVENDER_DEEP, p.shape), step(-p[..., 2], 0.05, 0.3) * 0.8)


def ear(side):
    lean = -side * 0.42
    turn = np.array(
        [[np.cos(lean), -np.sin(lean), 0], [np.sin(lean), np.cos(lean), 0], [0, 0, 1]]
    )

    def local(p):
        return p @ turn

    def shell(p):
        return ell(local(p), (0, 0, 0), (0.105, 0.135, 0.06))

    def hollow(p):
        return ell(local(p), (0, 0.012, 0.062), (0.07, 0.095, 0.05))

    def field(p):
        return smax(shell(p), -hollow(p), 0.012)

    def colour(p):
        inside = 1.0 - step(hollow(p), -0.004, 0.012)
        return mix(np.broadcast_to(LAVENDER, p.shape).copy(), np.broadcast_to(INNER_EAR, p.shape), inside)

    return sculpt(field, colour, (-0.19, -0.19, -0.1), (0.19, 0.19, 0.1), 0.016)


def arm(side):
    def field(p):
        upper = ell(p, (0, -0.15, 0), (0.118, 0.215, 0.118))
        hand = ell(p, (side * 0.036, -0.292, 0.044), (0.108, 0.1, 0.112))
        return smin(upper, hand, 0.06)

    def colour(p):
        return mix(
            np.broadcast_to(LAVENDER, p.shape).copy(),
            np.broadcast_to(BELLY, p.shape),
            step(-p[..., 1], 0.27, 0.4) * 0.45,
        )

    return sculpt(field, colour, (-0.2, -0.43, -0.16), (0.2, 0.1, 0.2), 0.02)


def toes(p, side):
    return np.minimum.reduce(
        [ell(p, (side * 0.006 + i * 0.076, -0.352, 0.262), (0.037, 0.034, 0.04)) for i in (-1, 0, 1)]
    )


def leg(side):
    def field(p):
        column = ell(p, (0, -0.19, 0), (0.138, 0.275, 0.152))
        foot = ell(p, (side * 0.006, -0.325, 0.078), (0.158, 0.11, 0.2))
        d = smin(smin(column, foot, 0.06), toes(p, side), 0.012)
        # A flat sole on the ground.
        return smax(d, -0.432 - p[..., 1], 0.012)

    def colour(p):
        nail = 1.0 - step(toes(p, side), -0.002, 0.012)
        base = mix(
            np.broadcast_to(LAVENDER, p.shape).copy(),
            np.broadcast_to(LAVENDER_DEEP, p.shape),
            step(-p[..., 1], 0.28, 0.42) * 0.6,
        )
        return mix(base, np.broadcast_to(NAIL, p.shape), nail)

    return sculpt(field, colour, (-0.2, -0.46, -0.19), (0.2, 0.11, 0.33), 0.018)


def ball(radii, colour, rings=10, segments=16):
    """A plain ellipsoid in one colour, for eyes, glints, teeth and the tail."""
    verts, faces = [], []
    for i in range(rings + 1):
        polar = np.pi * i / rings
        for k in range(segments):
            turn = 2 * np.pi * k / segments
            verts.append([np.sin(polar) * np.cos(turn), np.cos(polar), np.sin(polar) * np.sin(turn)])
    for i in range(rings):
        for k in range(segments):
            a, b = i * segments + k, i * segments + (k + 1) % segments
            c, d = a + segments, b + segments
            faces += [[a, b, c], [b, d, c]]
    unit = np.array(verts)
    normals = unit / np.array(radii)
    normals /= np.linalg.norm(normals, axis=-1, keepdims=True)
    return unit * np.array(radii), normals, np.broadcast_to(colour, unit.shape).copy(), np.array(faces)


class Writer:
    def __init__(self):
        self.blob = bytearray()
        self.views, self.accessors, self.meshes, self.nodes, self.materials = [], [], [], [], []

    def accessor(self, data, kind, component, target):
        data = np.ascontiguousarray(data)
        while len(self.blob) % 4:
            self.blob.append(0)
        self.views.append(
            {"buffer": 0, "byteOffset": len(self.blob), "byteLength": data.nbytes, "target": target}
        )
        self.blob += data.tobytes()
        accessor = {
            "bufferView": len(self.views) - 1,
            "componentType": component,
            "count": len(data) if kind != "SCALAR" else data.size,
            "type": kind,
        }
        if kind == "VEC3" and target == 34962:
            accessor["min"] = data.min(axis=0).tolist()
            accessor["max"] = data.max(axis=0).tolist()
        self.accessors.append(accessor)
        return len(self.accessors) - 1

    def primitive(self, verts, normals, colours, faces, material):
        attributes = {
            "POSITION": self.accessor(verts.astype(np.float32), "VEC3", 5126, 34962),
            "NORMAL": self.accessor(normals.astype(np.float32), "VEC3", 5126, 34962),
        }
        if colours is not None:
            rgba = np.concatenate([colours, np.ones((len(colours), 1))], axis=1)
            attributes["COLOR_0"] = self.accessor(rgba.astype(np.float32), "VEC4", 5126, 34962)
        wide = len(verts) > 65535
        indices = faces.astype(np.uint32 if wide else np.uint16).reshape(-1)
        return {
            "attributes": attributes,
            "indices": self.accessor(indices, "SCALAR", 5125 if wide else 5123, 34963),
            "material": material,
        }

    def mesh(self, name, primitives):
        self.meshes.append({"name": name, "primitives": primitives})
        return len(self.meshes) - 1

    def node(self, name, mesh, at=None, **more):
        node = {"name": name, "mesh": mesh, **more}
        if at is not None:
            node["translation"] = [float(x) for x in at]
        self.nodes.append(node)

    def material(self, name, colour=(1, 1, 1), rough=0.82, emissive=None, double=False):
        material = {
            "name": name,
            "pbrMetallicRoughness": {
                "baseColorFactor": [*map(float, colour), 1.0],
                "metallicFactor": 0.0,
                "roughnessFactor": rough,
            },
        }
        if emissive:
            material["emissiveFactor"] = list(emissive)
        if double:
            material["doubleSided"] = True
        self.materials.append(material)
        return len(self.materials) - 1

    def save(self, path, scene_nodes):
        while len(self.blob) % 4:
            self.blob.append(0)
        doc = {
            "asset": {"version": "2.0", "generator": "tools/build-nili.py"},
            "scene": 0,
            "scenes": [{"name": "Nili", "nodes": scene_nodes}],
            "nodes": self.nodes,
            "materials": self.materials,
            "meshes": self.meshes,
            "accessors": self.accessors,
            "bufferViews": self.views,
            "buffers": [{"byteLength": len(self.blob)}],
        }
        text = json.dumps(doc, ensure_ascii=False, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        total = 12 + 8 + len(text) + 8 + len(self.blob)
        with open(path, "wb") as out:
            out.write(struct.pack("<4sII", b"glTF", 2, total))
            out.write(struct.pack("<I4s", len(text), b"JSON") + text)
            out.write(struct.pack("<I4s", len(self.blob), b"BIN\0") + bytes(self.blob))


def outfit(writer):
    """Copies the tunic and the scarf from the model they were made for."""
    data = (ROOT / "nili-outfit.glb").read_bytes()
    size = struct.unpack("<I", data[12:16])[0]
    doc = json.loads(data[20 : 20 + size])
    blob = data[20 + size + 8 :]

    def read(index):
        accessor = doc["accessors"][index]
        view = doc["bufferViews"][accessor["bufferView"]]
        kind = {5126: np.float32, 5123: np.uint16, 5125: np.uint32}[accessor["componentType"]]
        width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3}[accessor["type"]]
        start = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        return np.frombuffer(blob, kind, accessor["count"] * width, start).reshape(-1, width)

    materials = {}
    for node in doc["nodes"]:
        if not node["name"].startswith(("Gefaltetes", "Halstuch", "Bronzene")):
            continue
        primitives = []
        for part in doc["meshes"][node["mesh"]]["primitives"]:
            old = doc["materials"][part["material"]]
            if part["material"] not in materials:
                materials[part["material"]] = writer.material(
                    old["name"],
                    old["pbrMetallicRoughness"]["baseColorFactor"][:3],
                    old["pbrMetallicRoughness"].get("roughnessFactor", 0.82),
                    double=old.get("doubleSided", False),
                )
            primitives.append(
                writer.primitive(
                    read(part["attributes"]["POSITION"]),
                    read(part["attributes"]["NORMAL"]),
                    None,
                    read(part["indices"]).reshape(-1, 3),
                    materials[part["material"]],
                )
            )
        extra = {k: node[k] for k in ("rotation", "scale") if k in node}
        writer.node(node["name"], writer.mesh(node["name"], primitives), node.get("translation"), **extra)


def main():
    w = Writer()
    skin = w.material("Nilis Haut", rough=0.8)
    eye = w.material("Auge", srgb(34, 24, 40), rough=0.2)
    glint = w.material("Lichtreflex", (1.0, 0.99, 0.95), emissive=(0.55, 0.55, 0.52))
    tooth = w.material("Milchzahn", srgb(252, 246, 232), rough=0.5)
    # Limbs first: the game finds them by their place in the file.
    for name, build, joint in (("Arm", arm, SHOULDER), ("Bein", leg, HIP)):
        for side in (-1.0, 1.0):
            w.mesh(f"{name} {int(side)}", [w.primitive(*build(side), skin)])
    scene_start = len(w.nodes)

    centre = np.array([0, 0.79, -0.03])
    v, n, c, f = sculpt(body, body_colour, (-0.5, 0.3, -0.42), (0.5, 1.26, 0.36), 0.024)
    w.node("Runder Körper", w.mesh("Körper", [w.primitive(v - centre, n, c, f, skin)]), centre)
    v, n, c, f = sculpt(head, head_colour, (-0.5, 0.86, -0.34), (0.5, 1.64, 0.68), 0.017)
    w.node("Kopf", w.mesh("Kopf", [w.primitive(v, n, c, f, skin)]))
    w.node("Schwanz", w.mesh("Schwanz", [w.primitive(*ball((0.05, 0.062, 0.05), LAVENDER_DEEP), skin)]), (0, 0.66, -0.345))
    for side in (-1, 1):
        w.node(f"Ohr {side}", w.mesh("Ohr", [w.primitive(*ear(side), skin)]), (side * 0.31, 1.545, 0.02))
        at = np.array([side * 0.2, 1.44, 0.283])
        w.node(f"Auge {side}", w.mesh("Auge", [w.primitive(*ball((0.06, 0.074, 0.036), np.ones(3)), eye)]), at)
        w.node(
            f"Augenlicht {side}",
            w.mesh("Lichtreflex", [w.primitive(*ball((0.021, 0.024, 0.012), np.ones(3), 6, 10), glint)]),
            at + (-0.02, 0.028, 0.03),
        )
        w.node(
            f"Augenglanz {side}",
            w.mesh("Glanz", [w.primitive(*ball((0.01, 0.011, 0.007), np.ones(3), 6, 10), glint)]),
            at + (0.021, -0.024, 0.031),
        )
        w.node(
            f"Milchzahn {side}",
            w.mesh("Zahn", [w.primitive(*ball((0.028, 0.034, 0.024), np.ones(3), 8, 12), tooth)]),
            (side * 0.12, 1.036, 0.556),
        )
    outfit(w)
    w.save(OUT, list(range(scene_start, len(w.nodes))))
    triangles = sum(a["count"] for a in w.accessors if a["type"] == "SCALAR") // 3
    print(f"{OUT}: {triangles} Dreiecke, {OUT.stat().st_size // 1024} KiB")


if __name__ == "__main__":
    sys.exit(main())
