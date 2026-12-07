"""An undirected graph on 0..n-1: return a coloring or a closed odd cycle."""
from collections import deque
from itertools import combinations

def bipartite(n: int, edges: list[tuple[int,int]]):
    graph = [[] for _ in range(n)]
    for u, v in edges:
        graph[u].append(v)
        graph[v].append(u)
    color, parent = [-1] * n, list(range(n))
    for root in range(n):
        if color[root] != -1:
            continue
        color[root] = 0
        queue = deque([root])
        while queue:
            u = queue.popleft()
            for v in graph[u]:
                if color[v] == -1:
                    color[v], parent[v] = 1-color[u], u
                    queue.append(v)
                elif color[v] == color[u]:
                    left = [u]
                    while parent[left[-1]] != left[-1]:
                        left.append(parent[left[-1]])
                    where = {x:i for i,x in enumerate(left)}
                    right = [v]
                    while right[-1] not in where:
                        right.append(parent[right[-1]])
                    return False, left[:where[right[-1]]+1] + list(reversed(right[:-1])) + [u]
    return True, color

def check(n, edges):
    ok, witness = bipartite(n, edges)
    brute = any(all(((mask >> u) ^ (mask >> v)) & 1 for u, v in edges)
                for mask in range(1 << n))
    assert ok == brute
    if ok:
        assert len(witness) == n and set(witness) <= {0,1}
        assert all(witness[u] != witness[v] for u,v in edges)
    else:
        assert witness[0] == witness[-1] and (len(witness)-1) % 2 == 1
        assert len(set(witness[:-1])) == len(witness)-1
        allowed = {frozenset(edge) for edge in edges}
        assert all(frozenset(pair) in allowed for pair in zip(witness,witness[1:]))
    return ok

def verify():
    total = positives = 0
    for n in range(7):
        options = list(combinations(range(n),2))
        for mask in range(1 << len(options)):
            positives += check(n,[edge for i,edge in enumerate(options) if mask >> i & 1])
            total += 1
    assert check(1,[(0,0)]) is False  # Loop is an odd cycle of length one.
    assert total == 33868
    print(f"{total} simple graphs; {positives} colorings; {total-positives} odd cycles; self-loop checked")

if __name__ == "__main__":
    verify()
