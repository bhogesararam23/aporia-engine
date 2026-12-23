def integrate(samples):
    total = 0.0
    for i in range(len(samples) - 1):
        total += (samples[i+1] - samples[i]) * (samples[i+1] + samples[i]) / 2.0
    return total