\* SPDX-License-Identifier: Apache-2.0
---- MODULE UnsafeCheckedCluster ----
(* Two TinyNodes with a history variable that reads neither e nor r.out but changes on a
   stuttering step; is_still must reject it at runtime. *)
EXTENDS TinyNode, Sequences
VARIABLES nodes, net, count
Range(sq) == {sq[i] : i \in DOMAIN sq}
TypeOK == /\ nodes \in [Id -> Node]
          /\ net \subseteq Message
          /\ count \in 0..1
Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}
        /\ count = 0
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ count' = IF r.node.v = nodes[p].v /\ r.node.acked = nodes[p].acked
                  THEN (IF count = 0 THEN 1 ELSE 0)
                  ELSE count
Next == \E p \in Id :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)
Spec == Init /\ [][Next]_<<nodes, net, count>>
CountBound == count <= 1
====
