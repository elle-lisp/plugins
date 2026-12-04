(elle/epoch 22)

;; The crypto plugin's post-quantum primitives: ML-KEM (FIPS 203) and
;; ML-DSA (FIPS 204). The known answers come from NIST ACVP and Wycheproof,
;; kept in vectors/crypto-pqc.json, which names the source of each.

(def [ok? plugin] (protect (import "plugin/crypto")))
(when (not ok?)
  (println "SKIP: crypto plugin not built")
  (exit 0))

(def here (path/parent (get (meta/location) :file)))
(def vectors (json/parse (file/read (path/join here "vectors/crypto-pqc.json")) :keys :keyword))

(defn hex->bytes [h]
  (let [out @[]]
    (each i in (range (/ (length h) 2))
      (push out (parse-int (slice h (* 2 i) (+ 2 (* 2 i))) 16)))
    (apply bytes (->list (freeze out)))))

(defn hex [h]
  "The lowercase spelling of hex text, as bytes->hex writes it."
  (bytes->hex (hex->bytes h)))

(defn flip-first [b]
  "b with its first byte inverted."
  (let [out (thaw b)]
    (put out 0 (bit/xor (get out 0) 255))
    (freeze out)))

(defn failure-kind [thunk]
  "The :error keyword of the error that thunk raises, or nil when it returns."
  (let [[ok? err] (protect (thunk))]
    (if ok? nil (get err :error))))

;; ── ML-KEM ───────────────────────────────────────────────────────

(def keygen (get plugin :ml-kem-keygen))
(def encap  (get plugin :ml-kem-encapsulate))
(def decap  (get plugin :ml-kem-decapsulate))

;; Each set's sizes are those of FIPS 203 Table 3; the shared secret is
;; always 32 bytes.
(each row in [[:ml-kem-512 800 1632 768] [:ml-kem-768 1184 2400 1088] [:ml-kem-1024 1568 3168 1568]]
  (let [[set pk-len sk-len ct-len] row
        pair (keygen set)
        sent (encap set (get pair :public))
        name (string set)]
    (assert (= (length (get pair :public)) pk-len) (string name ": the public key's length"))
    (assert (= (length (get pair :secret)) sk-len) (string name ": the secret key's length"))
    (assert (= (length (get sent :ciphertext)) ct-len) (string name ": the ciphertext's length"))
    (assert (= (length (get sent :shared)) 32) (string name ": the shared secret is 32 bytes"))
    (assert (= (bytes->hex (decap set (get pair :secret) (get sent :ciphertext)))
               (bytes->hex (get sent :shared)))
            (string name ": decapsulation recovers the sender's shared secret"))
    (assert (not (= (bytes->hex (get (keygen set) :public)) (bytes->hex (get pair :public))))
            (string name ": each keygen draws a new key pair"))
    (assert (not (= (bytes->hex (get (encap set (get pair :public)) :ciphertext))
                    (bytes->hex (get sent :ciphertext))))
            (string name ": each encapsulation draws a new ciphertext"))
    (let [other (decap set (get pair :secret) (flip-first (get sent :ciphertext)))]
      (assert (= (length other) 32) (string name ": a changed ciphertext still decapsulates to 32 bytes"))
      (assert (not (= (bytes->hex other) (bytes->hex (get sent :shared))))
              (string name ": a changed ciphertext decapsulates to another secret")))
    (assert (= (failure-kind (fn [] (encap set (bytes 1 2 3)))) :range-error)
            (string name ": a short public key is a range-error"))
    (assert (= (failure-kind (fn [] (decap set (bytes 1 2 3) (get sent :ciphertext)))) :range-error)
            (string name ": a short secret key is a range-error"))
    (assert (= (failure-kind (fn [] (decap set (get pair :secret) (bytes 1 2 3)))) :range-error)
            (string name ": a short ciphertext is a range-error"))))

;; A key of one set is the wrong length for another.
(let [pair (keygen :ml-kem-768)]
  (assert (= (failure-kind (fn [] (encap :ml-kem-1024 (get pair :public)))) :range-error)
          "an ML-KEM-768 public key under :ml-kem-1024 is a range-error"))

;; Known answers: ACVP tcId 86 decapsulates a valid ciphertext, and tcId 87
;; a changed one, whose answer is the implicit rejection secret.
(each v in (get vectors :ml-kem-768-decapsulation)
  (assert (= (bytes->hex (decap :ml-kem-768 (hex->bytes (get v :dk)) (hex->bytes (get v :c))))
             (hex (get v :k)))
          (string "ml-kem-decapsulate reproduces ACVP tcId " (get v :tcId) ", " (get v :reason))))

;; ACVP tcId 136: a public key with a coefficient past the modulus.
(let [v (get (get vectors :ml-kem-768-encapsulation-key-check) 0)]
  (assert (= (failure-kind (fn [] (encap :ml-kem-768 (hex->bytes (get v :ek))))) :value-error)
          "ml-kem-encapsulate: a public key that fails the FIPS 203 modulus check is a value-error"))

;; ACVP tcId 126: a secret key whose embedded hash of the public key is wrong.
(let [v (get (get vectors :ml-kem-768-decapsulation-key-check) 0)
      c (hex->bytes (get (get (get vectors :ml-kem-768-decapsulation) 0) :c))]
  (assert (= (failure-kind (fn [] (decap :ml-kem-768 (hex->bytes (get v :dk)) c))) :value-error)
          "ml-kem-decapsulate: a secret key that fails the FIPS 203 hash check is a value-error"))

;; The set argument.
(assert (= (failure-kind (fn [] (keygen "ml-kem-768"))) :type-error) "ml-kem-keygen: a set that is not a keyword is a type-error")
(assert (= (failure-kind (fn [] (keygen :ml-kem-999))) :value-error) "ml-kem-keygen: an unknown set is a value-error")
(assert (= (failure-kind (fn [] (keygen :ml-dsa-65))) :value-error) "ml-kem-keygen: an ML-DSA set is a value-error")
(assert (= (failure-kind (fn [] (encap :ml-kem-999 (bytes 1)))) :value-error) "ml-kem-encapsulate: an unknown set is a value-error")
(assert (= (failure-kind (fn [] (decap :ml-kem-999 (bytes 1) (bytes 1)))) :value-error) "ml-kem-decapsulate: an unknown set is a value-error")
(assert (= (failure-kind (fn [] (encap :ml-kem-768 42))) :type-error) "ml-kem-encapsulate: a public key that is not bytes is a type-error")

;; ── ML-DSA ───────────────────────────────────────────────────────

(def dsa-public (get plugin :ml-dsa-public))
(def dsa-sign   (get plugin :ml-dsa-sign))
(def dsa-verify (get plugin :ml-dsa-verify))

(def seed (hex->bytes "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"))

;; Each set's sizes are those of FIPS 204 Table 2. The keygen vectors are
;; ACVP's first test of each set, in the order of this table.
(def dsa-sets [[:ml-dsa-44 "ML-DSA-44" 1312 2420] [:ml-dsa-65 "ML-DSA-65" 1952 3309] [:ml-dsa-87 "ML-DSA-87" 2592 4627]])

(each i in (range 3)
  (let [[set acvp-name pk-len sig-len] (get dsa-sets i)
        name (string set)
        v (get (get vectors :ml-dsa-keygen) i)
        pk (dsa-public set seed)
        sig (dsa-sign set seed "the wallet ledger entry")]
    (assert (= (get v :set) acvp-name) (string name ": the vector is of this set"))
    (assert (= (bytes->hex (dsa-public set (hex->bytes (get v :seed)))) (hex (get v :pk)))
            (string name ": ml-dsa-public reproduces ACVP keyGen tcId " (get v :tcId)))
    (assert (= (length pk) pk-len) (string name ": the public key's length"))
    (assert (= (length sig) sig-len) (string name ": the signature's length"))
    (assert (= (dsa-verify set pk "the wallet ledger entry" sig) true) (string name ": a signature verifies"))
    (assert (= (dsa-verify set pk (bytes 116 104 101) (dsa-sign set seed "the")) true)
            (string name ": a message given as bytes verifies against the same message as a string"))
    (let [again (dsa-sign set seed "the wallet ledger entry")]
      (assert (not (= (bytes->hex again) (bytes->hex sig))) (string name ": signing is hedged, so two signatures differ"))
      (assert (= (dsa-verify set pk "the wallet ledger entry" again) true) (string name ": the second signature verifies too")))
    (assert (= (dsa-verify set pk "another entry" sig) false) (string name ": a signature over another message is refused"))
    (assert (= (dsa-verify set pk "the wallet ledger entry" (flip-first sig)) false) (string name ": a changed signature is refused"))
    (assert (= (dsa-verify set (dsa-public set (flip-first seed)) "the wallet ledger entry" sig) false)
            (string name ": a signature under another key is refused"))
    (assert (= (failure-kind (fn [] (dsa-public set (bytes 1 2 3)))) :range-error) (string name ": a short seed is a range-error"))
    (assert (= (failure-kind (fn [] (dsa-sign set (bytes 1 2 3) "m"))) :range-error) (string name ": sign: a short seed is a range-error"))
    (assert (= (failure-kind (fn [] (dsa-verify set (bytes 1 2 3) "m" sig))) :range-error) (string name ": a short public key is a range-error"))
    (assert (= (failure-kind (fn [] (dsa-verify set pk "m" (bytes 1 2 3)))) :range-error) (string name ": a short signature is a range-error"))))

;; A key of one set is the wrong length for another.
(assert (= (failure-kind (fn [] (dsa-verify :ml-dsa-65 (dsa-public :ml-dsa-44 seed) "m" (dsa-sign :ml-dsa-65 seed "m")))) :range-error)
        "an ML-DSA-44 public key under :ml-dsa-65 is a range-error")

;; Wycheproof tcId 1, "baseline": a signature with an empty context, as
;; the plugin signs. A change to its first byte, which is in c-tilde, is
;; refused (as in Wycheproof tcId 8).
(let [v (get vectors :ml-dsa-44-verify)
      pk (hex->bytes (get v :pk))
      msg (hex->bytes (get v :msg))
      sig (hex->bytes (get v :sig))]
  (assert (= (dsa-verify :ml-dsa-44 pk msg sig) true) "ml-dsa-verify accepts Wycheproof tcId 1")
  (assert (= (dsa-verify :ml-dsa-44 pk msg (flip-first sig)) false) "ml-dsa-verify refuses the Wycheproof signature with c-tilde changed"))

;; The set argument, and the other argument types.
(assert (= (failure-kind (fn [] (dsa-public "ml-dsa-65" seed))) :type-error) "ml-dsa-public: a set that is not a keyword is a type-error")
(assert (= (failure-kind (fn [] (dsa-public :ml-dsa-99 seed))) :value-error) "ml-dsa-public: an unknown set is a value-error")
(assert (= (failure-kind (fn [] (dsa-sign :ml-kem-768 seed "m"))) :value-error) "ml-dsa-sign: an ML-KEM set is a value-error")
(assert (= (failure-kind (fn [] (dsa-verify :ml-dsa-99 seed "m" seed))) :value-error) "ml-dsa-verify: an unknown set is a value-error")
(assert (= (failure-kind (fn [] (dsa-sign :ml-dsa-65 42 "m"))) :type-error) "ml-dsa-sign: a seed that is not bytes is a type-error")
(assert (= (failure-kind (fn [] (dsa-sign :ml-dsa-65 seed 42))) :type-error) "ml-dsa-sign: a message that is not bytes is a type-error")
