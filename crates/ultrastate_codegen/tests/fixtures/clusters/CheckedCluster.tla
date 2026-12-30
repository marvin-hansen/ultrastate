\* SPDX-License-Identifier: Apache-2.0
---- MODULE CheckedCluster ----
(* Two TinyNodes with a Stuttering::Checked history variable that stays unchanged whenever
   r.node = nodes[p] in every reachable state. *)
EXTENDS TinyNode, Sequences
VARIABLES nodes, net, seen_max
Range(sq) == {sq[i] : i \in DOMAIN sq}
TypeOK == /\ nodes \in [Id -> Node]
          /\ net \subseteq Message
          /\ seen_max \in Val
Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}
        /\ seen_max = 0
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ seen_max' = IF r.node.v > seen_max THEN r.node.v ELSE seen_max
Next == \E p \in Id :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)
Spec == Init /\ [][Next]_<<nodes, net, seen_max>>
SeenBound == seen_max <= 1
====
