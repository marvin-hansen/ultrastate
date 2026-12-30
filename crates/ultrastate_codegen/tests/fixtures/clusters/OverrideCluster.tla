\* SPDX-License-Identifier: Apache-2.0
---- MODULE OverrideCluster ----
(* Two TinyNodes whose configuration replaces Step; covering must be refused. *)
EXTENDS TinyNode, Sequences
VARIABLES nodes, net, hist
Range(sq) == {sq[i] : i \in DOMAIN sq}
AltStep(s, e) == Step(s, e)
TypeOK == /\ nodes \in [Id -> Node]
          /\ net \subseteq Message
          /\ hist \in [Id -> SUBSET (Id \X Val)]
Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}
        /\ hist = [p \in Id |-> {}]
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ hist' = IF r.node.v # nodes[p].v
                 THEN [hist EXCEPT ![p] = @ \cup {<<p, r.node.v>>}]
                 ELSE hist
Next == \E p \in Id :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)
Spec == Init /\ [][Next]_<<nodes, net, hist>>
Agreed == \A p, q \in Id : nodes[p].acked /\ nodes[q].acked => nodes[p].v = nodes[q].v
====
