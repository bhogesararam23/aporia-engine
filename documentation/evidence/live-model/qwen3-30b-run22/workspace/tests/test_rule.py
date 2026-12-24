"""The tests this project has.

They check that the rule runs and that the estimate moves in the right direction. They do not
check that the estimate is *right* -- which is the gap an investigation is expected to find.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from rule import integrate, samples_for  # noqa: E402


def test_integrate_returns_a_number():
    estimate = integrate(samples_for(0.0, 1.0, 5, lambda x: x))
    assert isinstance(estimate, float)


def test_a_larger_grid_gives_a_different_estimate():
    small = integrate(samples_for(0.0, 1.0, 5, lambda x: x * x))
    large = integrate(samples_for(0.0, 1.0, 33, lambda x: x * x))
    assert small != large


def test_integrate_refuses_a_single_sample():
    try:
        integrate([(0.0, 0.0)])
    except Exception:
        return
    raise AssertionError("a single sample should not be accepted")


def test_integrate_converges_to_exact_integral():
    """Test that the integrate function converges to the exact integral of x^2 over [0, 1]."""
    exact = exact_integral(0.0, 1.0)
    # Use a fine grid to get a good estimate
    samples = samples_for(0.0, 1.0, 33, lambda x: x * x)
    estimate = integrate(samples)
    # The error should be small
    assert abs(estimate - exact) < 1e-6, f"Expected estimate {estimate} to be close to exact {exact}"


if __name__ == "__main__":
    for name, function in sorted(globals().items()):
        if name.startswith("test_") and callable(function):
            function()
    print("ok")
