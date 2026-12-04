#!/usr/bin/env elle
(elle/epoch 22)

;; Test suite for the sixel plugin

(def [ok? sixel] (protect (import "plugin/sixel")))
(when (not ok?)
  (println "SKIP: sixel plugin not built")
  (exit 0))

(defn failure-kind [thunk]
  "The :error keyword of the error that thunk raises, or nil when it returns."
  (let [[ok? e] (protect (thunk))]
    (if ok? nil (get e :error))))

;; ── The sequence ──────────────────────────────────────────────────────

(def red (sixel:encode 1 1 b[255 0 0] {:diffusion 0}))
(assert (string? red) "encode answers a string")
(assert (string/starts-with? red "\x1bP") "the sequence opens with ESC P")
(assert (string/ends-with? red "\x1b\\") "the sequence closes with ESC \\")
(assert (string/contains? red "2;100;0;0") "red is palette color 100% 0% 0%")

(def two (sixel:encode 2 1 b[255 0 0 0 0 255] {:diffusion 0}))
(assert (string/contains? two "\"1;1;2;1")
        "the raster attributes state a 2×1 image of square pixels")

;; ── Pixel layouts ─────────────────────────────────────────────────────

(assert (= (sixel:encode 2 1 b[255 0 0 255 0 0 255 255] {:diffusion 0}) two)
        "opaque RGBA encodes as the same RGB")
(assert (= (sixel:encode 2 1 @b[255 0 0 0 0 255] {:diffusion 0}) two)
        "@bytes encodes as bytes")
(assert (= (sixel:encode 2 1 b[255 0 0 0 0 255])
           (sixel:encode 2 1 b[255 0 0 0 0 255] {}))
        "an empty opts is the defaults")

(def clear (sixel:encode 2 1 b[255 0 0 0 0 0 255 127]))
(assert (not (string/contains? clear "#"))
        "a pixel with alpha below 128 draws nothing, so no color is defined")

;; ── Options ───────────────────────────────────────────────────────────

(def four b[255 0 0 0 255 0 0 0 255 255 255 0])
(assert (string/contains? (sixel:encode 2 2 four {:diffusion 0}) "#3;2;")
        "four colors take four palette entries")
(assert (not (string/contains? (sixel:encode 2 2 four {:colors 2 :diffusion 0})
                               "#2;2;"))
        ":colors 2 caps the palette at two entries")
(assert (string? (sixel:encode 2 2 four {:diffusion 0.5})) "a float diffusion")
(assert (string? (sixel:encode 2 2 four {:colors 256 :diffusion 1}))
        "the upper bounds")

;; ── Errors ────────────────────────────────────────────────────────────

(assert (= (failure-kind (fn [] (sixel:encode "1" 1 b[0 0 0]))) :type-error)
        "a width that is not an integer")
(assert (= (failure-kind (fn [] (sixel:encode 1 1.0 b[0 0 0]))) :type-error)
        "a height that is not an integer")
(assert (= (failure-kind (fn [] (sixel:encode 1 1 [0 0 0]))) :type-error)
        "pixels that are not bytes")
(assert (= (failure-kind (fn [] (sixel:encode 1 1 b[0 0 0] [:colors 2])))
           :type-error) "opts that is not a struct")
(assert (= (failure-kind (fn [] (sixel:encode 1 1 b[0 0 0] {:colors 2.0})))
           :type-error) "a :colors that is not an integer")
(assert (= (failure-kind (fn [] (sixel:encode 1 1 b[0 0 0] {:diffusion "0"})))
           :type-error) "a :diffusion that is not a number")

(assert (= (failure-kind (fn [] (sixel:encode 0 1 b[]))) :range-error)
        "a width of 0")
(assert (= (failure-kind (fn [] (sixel:encode 1 -1 b[0 0 0]))) :range-error)
        "a negative height")
(assert (= (failure-kind (fn [] (sixel:encode 1 1 b[0 0 0 0 0]))) :range-error)
        "a length that fits neither layout")
(assert (= (failure-kind (fn [] (sixel:encode 1 1 b[0 0 0] {:colors 1})))
           :range-error) ":colors below 2")
(assert (= (failure-kind (fn [] (sixel:encode 1 1 b[0 0 0] {:colors 257})))
           :range-error) ":colors above 256")
(assert (= (failure-kind (fn [] (sixel:encode 1 1 b[0 0 0] {:diffusion 1.5})))
           :range-error) ":diffusion above 1")
(assert (= (failure-kind (fn [] (sixel:encode 1 1 b[0 0 0] {:diffusion -0.1})))
           :range-error) ":diffusion below 0")

(assert (= (failure-kind (fn [] (sixel:encode 1 1 b[0 0 0] {:colours 2})))
           :value-error) "a key that no option names")

;; ── A kind only the plugin spells ─────────────────────────────────────
;;
;; The encoder refuses an image wider than 1,000,000 pixels. This file never
;; writes the error's kind as a keyword, so the reader cannot have learned its
;; spelling; the instance learns it from the plugin, through the call's ctx.

(def wide (bytes (string/repeat "\0" 3000003)))
(def wide-kind (failure-kind (fn [] (sixel:encode 1000001 1 wide))))
(assert (= (string wide-kind) "sixel-error")
        "the encoder's refusal is an error whose kind prints by name")

(println "sixel: all tests passed")
