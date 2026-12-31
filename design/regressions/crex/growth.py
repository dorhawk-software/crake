"""Check the archived 2x GPUI arrival sequence in each appearance."""
from io import BytesIO
from pathlib import Path
from zipfile import ZipFile
from PIL import Image, ImageChops

with ZipFile(Path(__file__).with_name("final.zip")) as archive:
    for theme in ("light", "dark"):
        previous = [0, 0]
        for sample in (0, 2, 5, 15):
            name = f"dev/crex/final/animate-{theme}-{sample}.png"
            frame = Image.open(BytesIO(archive.read(name))).convert("RGB")
            r, g, _ = frame.crop((838, 206, 869, 300)).split()
            mask = ImageChops.subtract(g, r).point(lambda k: 255 if k >= 32 else 0)
            heights = []
            for left, right, expected in [(0, 12, 4), (12, 31, 14)]:
                box = mask.crop((left, 0, right, 94)).getbbox()
                if box is None:
                    heights.append(0)
                    continue
                x, y, end, bottom = box
                assert x + left == expected and end - x == 6, (name, box)
                assert 89 <= bottom <= 90, (name, box)
                heights.append(bottom - y)
            assert all(a <= b for a, b in zip(previous, heights)), name
            if sample == 0:
                assert heights[0] > 0 and heights[1] == 0, name
            if sample == 5:
                assert 0 < heights[1] < 58, name
            previous = heights
            print(theme, sample, heights)
        assert previous == [80, 58], theme
