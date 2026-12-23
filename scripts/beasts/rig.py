"""The one skeleton all four-legged beasts share; src/world/beastRig.ts
expects these names in this order."""

BONES = [
    ("root", None),
    ("body", "root"),
    ("hips", "body"),
    ("spine", "body"),
    ("chest", "spine"),
    ("neck1", "chest"),
    ("neck2", "neck1"),
    ("head", "neck2"),
    ("jaw", "head"),
    ("ear_l", "head"),
    ("ear_r", "head"),
    ("tail1", "hips"),
    ("tail2", "tail1"),
    ("tail3", "tail2"),
    ("thigh_l", "hips"),
    ("shin_l", "thigh_l"),
    ("hock_l", "shin_l"),
    ("hoof_l", "hock_l"),
    ("thigh_r", "hips"),
    ("shin_r", "thigh_r"),
    ("hock_r", "shin_r"),
    ("hoof_r", "hock_r"),
    ("scap_l", "chest"),
    ("upper_l", "scap_l"),
    ("fore_l", "upper_l"),
    ("cannon_l", "fore_l"),
    ("toe_l", "cannon_l"),
    ("scap_r", "chest"),
    ("upper_r", "scap_r"),
    ("fore_r", "upper_r"),
    ("cannon_r", "fore_r"),
    ("toe_r", "cannon_r"),
]
NAMES = [b for b, _ in BONES]


def skeleton(heads):
    """heads: name -> (x, y, z) for the left side and the middle; the right
    side mirrors. Also the ground points of the four feet ('foot_fore',
    'foot_hind') and the tip of the head ('nose')."""
    out = []
    for name, parent in BONES:
        if name.endswith("_r"):
            x, y, z = heads[name[:-2] + "_l"]
            h = (-x, y, z)
        else:
            h = tuple(heads[name])
        out.append({"name": name, "parent": parent, "head": [round(float(v), 5) for v in h]})
    return out
