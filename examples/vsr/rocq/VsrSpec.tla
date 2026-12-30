------------------------------ MODULE VsrSpec ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
EXTENDS VsrCluster

ASSUME Constants == /\ N \in Nat
                    /\ N % 2 = 1
                    /\ MaxView \in Nat
                    /\ MaxLog \in Nat
                    /\ MaxOp \in Nat
                    /\ MaxNonce \in Nat
                    /\ DiskView = TRUE
                    /\ Buggy = FALSE
=============================================================================
