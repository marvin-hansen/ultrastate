-------------------------- MODULE ParliamentSpec ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
EXTENDS ParliamentCluster

ASSUME Constants == /\ N \in Nat \ {0}
                    /\ MaxBallot \in Nat
                    /\ MaxDecree \in Nat
                    /\ MaxNumber \in Nat
                    /\ Buggy = FALSE
=============================================================================
