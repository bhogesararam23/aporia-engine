"""Call one function with inputs made from examples, and say what a caller sees.

The host starts this twice, on the original files and on the changed ones, with the same order, and compares.
Inputs come from the order alone, so both runs make the same ones. One JSON object a line on stdout.
"""

import ast
import copy
import hashlib
import importlib
import inspect
import io
import itertools
import json
import os
import random
import re
import signal
import sys
import time

CALL_SECONDS = 0.25
SLOW_CALLS = 20
SHOWN = 160
OUT = sys.stdout


class TooSlow(BaseException):
    """Not an Exception, so that the function's own `except Exception` does not catch it."""


def say(**line):
    OUT.write(json.dumps(line) + "\n")
    OUT.flush()


def number(value, rng):
    choices = [value + 1, value - 1, -value, 0, value * 2, value + rng.randint(-10, 10), rng.randint(-100, 100)]
    if isinstance(value, float):
        choices += [value + rng.uniform(-1, 1), value / 2, value + 0.5, value if value != value else float(round(value, 1))]
        return float(rng.choice(choices))
    return rng.choice(choices)


def digits(value, rng):
    """`value` with one of the numbers in it changed, in the same width, longer or shorter, or with zeros in front."""
    found = rng.choice(list(re.finditer(r"[0-9]+", value)))
    old, width = found[0], len(found[0])
    other = rng.randint(0, 10**width - 1)
    new = rng.choice(
        [
            str(other).zfill(width),
            str(other)[: rng.randint(1, width)].zfill(width),
            str(max(0, int(old) + rng.choice((-1, 1)))).zfill(width),
            old[: rng.randint(1, width)],
            old + str(rng.randint(0, 9)),
        ]
    )
    return value[: found.start()] + new + value[found.end() :]


def text(value, rng):
    # A date, a version, a size: letters put in at random mostly make nonsense of these.
    if rng.random() < 0.5 and re.search(r"[0-9]", value):
        return digits(value, rng)
    letters = sorted(set(value)) + list("aZ 0,.")
    place = rng.randint(0, len(value))
    kind = rng.randrange(7)
    if kind == 0:
        return value[:place] + rng.choice(letters) + value[place:]
    if kind == 1:
        return value[:place] + value[place + 1 :]
    if kind == 2:
        return value[:place] + rng.choice(letters) + value[place + 1 :]
    if kind == 3:
        return value + value[:place]
    if kind == 4:
        return value[::-1]
    if kind == 5:
        return value.swapcase()
    return value[:place]


def items(value, rng):
    kept = list(value)
    if not kept:
        return kept
    kind, place = rng.randrange(7), rng.randrange(len(kept))
    if kind in (0, 1):
        kept[place] = near(kept[place], rng)
    elif kind == 2:
        del kept[place]
    elif kind == 3:
        kept.insert(place, copy.deepcopy(rng.choice(kept)))
    elif kind == 4:
        rng.shuffle(kept)
    elif kind == 5:
        kept.append(near(rng.choice(kept), rng))
    else:
        kept = kept[:place]
    return kept


def near(value, rng):
    """A value of the same type, near the one given."""
    if isinstance(value, bool):
        return not value
    if isinstance(value, (int, float)):
        return number(value, rng)
    if isinstance(value, str):
        return text(value, rng)
    if isinstance(value, bytes):
        return text(value.decode("latin-1"), rng).encode("latin-1", "replace")
    if isinstance(value, (list, tuple)):
        return type(value)(items(value, rng))
    if isinstance(value, dict):
        pairs = [(k, near(v, rng)) if rng.random() < 0.5 else (near(k, rng), v) for k, v in value.items()]
        return dict(pairs[: rng.randint(0, len(pairs))] if rng.random() < 0.3 else pairs)
    return value


def small(value, depth=0):
    """Whether an input is small enough that a slow answer is the function's doing."""
    if isinstance(value, (int, float)):
        return abs(value) <= 10_000 or value != value
    if isinstance(value, dict):
        return depth < 5 and len(value) <= 50 and all(small(v, depth + 1) for v in value.items())
    if isinstance(value, (str, bytes)):
        return len(value) <= 200
    if isinstance(value, (list, tuple)):
        return depth < 5 and len(value) <= 200 and all(small(v, depth + 1) for v in value)
    return True


def read(example):
    """`[5, 3], key=None` as positional and named arguments."""
    call = ast.parse("f(" + example + ")", mode="eval").body
    if not isinstance(call, ast.Call) or any(k.arg is None for k in call.keywords):
        raise ValueError(example)
    named = {k.arg: ast.literal_eval(k.value) for k in call.keywords}
    return tuple(ast.literal_eval(a) for a in call.args), named


def shown(arguments, named):
    return ", ".join([repr(a) for a in arguments] + [f"{k}={v!r}" for k, v in named.items()])


def made(examples, count, rng):
    """Pairs of an input and the number of the example that it comes from; first the examples themselves."""
    pool, seen = list(enumerate(examples)), {shown(*e) for e in examples}
    yield from pool
    done = len(examples)
    for _ in range(count * 20):
        if done >= count:
            return
        source, (arguments, named) = rng.choice(pool[: len(examples)] if rng.random() < 0.5 else pool[-200:])
        for _ in range(rng.randint(1, 3)):
            place = rng.randrange(max(1, len(arguments) + len(named)))
            arguments = tuple(near(v, rng) if i == place else v for i, v in enumerate(arguments))
            named = {k: near(v, rng) if i == place else v for i, (k, v) in enumerate(named.items(), len(arguments))}
        words = shown(arguments, named)
        if words not in seen and all(map(small, arguments)) and all(map(small, named.values())):
            seen.add(words)
            pool.append((source, (arguments, named)))
            done += 1
            yield pool[-1]


def away(words, example):
    """How far an input is from its example: of the same length is near, then how long the part is that differs."""
    shorter = min(len(words), len(example))
    start = next((i for i in range(shorter) if words[i] != example[i]), shorter)
    end = next((i for i in range(shorter - start) if words[-1 - i] != example[-1 - i]), shorter - start)
    return abs(len(words) - len(example)) * 1000 + max(len(words), len(example)) - start - end


def plain(value):
    if hasattr(value, "tolist") and hasattr(value, "shape"):
        return f"{type(value).__name__}({value.tolist()!r})"
    if isinstance(value, (set, frozenset)) and value:
        # Two equal sets may list their items in another order.
        return type(value).__name__ + "{" + ", ".join(sorted(map(plain, value))) + "}"
    return re.sub(r" at 0x[0-9a-fA-F]+", "", repr(value))


def short(words):
    return words if len(words) <= SHOWN else words[:SHOWN] + "..."


def digest(words):
    return hashlib.sha256(words.encode("utf-8", "replace")).hexdigest()[:16]


def one(function, arguments, named, lines, file):
    """What a caller sees of one call: the result or the error, the arguments afterwards, and what was printed."""
    arguments, named = copy.deepcopy((arguments, named))

    def trace(frame, event, _):
        if frame.f_code.co_filename != file:
            return None
        if event == "line":
            lines.add(frame.f_lineno)
        return trace

    random.seed(0)
    printed = sys.stdout = io.StringIO()
    if hasattr(signal, "setitimer"):
        signal.setitimer(signal.ITIMER_REAL, CALL_SECONDS)
    if lines is not None:
        sys.settrace(trace)
    try:
        value = function(*arguments, **named)
        if inspect.isgenerator(value):
            value = list(itertools.islice(value, 1000))
        words = plain(value)
        seen = {"t": type(value).__name__, "r": digest(words), "s": short(words)}
        if isinstance(value, (list, tuple, str, bytes, dict, set, frozenset)):
            seen["n"] = len(value)
            seen["b"] = digest("\n".join(sorted(map(plain, value))))
        elif isinstance(value, (int, float)) and not isinstance(value, bool) and abs(value) < 1e300:
            seen["v"] = float(value)
    except TooSlow:
        return None
    except BaseException as error:  # what it raises is behaviour, and `exit()` is too
        kind = type(error).__name__
        seen = {"e": kind, "r": digest(kind), "s": short(f"raises {kind}: {error}" if str(error) else f"raises {kind}")}
    finally:
        sys.settrace(None)
        if hasattr(signal, "setitimer"):
            signal.setitimer(signal.ITIMER_REAL, 0)
        sys.stdout = OUT
    seen["a"] = digest(plain(arguments) + plain(named))
    seen["o"] = digest(printed.getvalue())
    return seen


def find(order):
    """The function, from the module that the file is when the project itself imports it."""
    file = os.path.abspath(order["file"])
    top, name = os.path.split(file[: -len(".py")])
    names = [name]
    while os.path.exists(os.path.join(top, "__init__.py")):
        top, package = os.path.split(top)
        names.insert(0, package)
    sys.path[:0] = [top, os.getcwd()]
    if names[-1] == "__init__":
        names.pop()
    sys.stdout = io.StringIO()
    try:
        found = importlib.import_module(".".join(names))
    finally:
        sys.stdout = OUT
    for part in order["function"].split("."):
        found = getattr(found, part)
    return found, file


def main():
    order = json.loads(sys.argv[1])
    try:
        examples = [read(e) for e in order["examples"]]
    except (ValueError, SyntaxError, TypeError):
        return say(problem="example")
    try:
        function, file = find(order)
    except AttributeError as error:
        return say(problem="function", said=str(error))
    except BaseException as error:  # a module may do anything while it loads
        return say(problem="import", said=f"{type(error).__name__}: {error}")
    if not callable(function) or inspect.iscoroutinefunction(function):
        return say(problem="kind", said=type(function).__name__)

    def late(*_):
        raise TooSlow

    if hasattr(signal, "setitimer"):
        signal.signal(signal.SIGALRM, late)
    rng, slow, end = random.Random(order["seed"]), 0, time.monotonic() + order["seconds"]
    for at, (source, (arguments, named)) in enumerate(made(examples, order["inputs"], rng)):
        if time.monotonic() > end or slow >= SLOW_CALLS:
            return say(stopped="time")
        lines = set()
        first = one(function, arguments, named, lines, file)
        again = first and one(function, arguments, named, None, file)
        if first is None or again is None:
            slow += 1
            say(i=at, slow=True)
            continue
        steady = all(first[k] == again[k] for k in "rao")
        words = shown(arguments, named)
        say(i=at, f=source, x=short(words), l=len(words), d=away(words, shown(*examples[source])), steady=steady,
            p=digest(repr(sorted(lines))), **first)
    return say(done=True)


main()
