//! A `Spend:` unit no question takes is judged by what restricts it too (#3841): read back from the pool the payment took
//! its mana from, a bare unit is ordinary mana and `C ArtifactSpells` mana only that restriction limits (CR 106.6). Which
//! units paid {S} (`for {S}`) and what a unit was spent as though it were (`as`, CR 609.4b) are in neither the history nor
//! the pool: a unit left that names {S}, or one of a type the payment may spend as another (Sunglasses of Urza's white as
//! red), fails as unjudgeable, and an `as` nothing allowed fails. Mana spent as though of any color or type (Mycosynth
//! Lattice, Outrageous Robbery's permission) is named by its own type, as the payment offers it when it asks.

use cantrip_script::{GameScript, ScriptFailure, run};

/// Mishra's Workshop played (line 10; "{T}: Add {C}{C}{C}. Spend this mana only to cast artifact spells."), then Sol Ring
/// ({1}) cast with `spend` and the Workshop tapped - before the cast when `before` (the cast on line 12), else while it is
/// paid (the cast on line 11). The pool holds that restricted mana alone, so the payment is made one way, unasked.
fn sol_ring(before: bool, spend: &str) -> Result<(), ScriptFailure> {
    let tap = "Bot1.Battlefield.Mishra's Workshop.Activate\n";
    let cast = format!("Bot1.Hand.Sol Ring.Cast(Spend: {spend})\n");
    let actions = if before { format!("{tap}{cast}") } else { format!("{cast}{tap}") };
    let text = format!(
        "[Bot1 Deck]\nMishra's Workshop\nSol Ring\nIsland x18\n\n[Bot2 Deck]\nIsland x20\n\n[Actions]\nBot1.Hand.Mishra's Workshop.Play\n{actions}Bot1.Pass\nBot2.Pass\n\n[Expect]\nBot1.Battlefield.Sol Ring.Tapped = false\n"
    );
    run(&GameScript::parse(&text, "unread-spend-restriction").unwrap()).map(|_| ())
}

#[test]
fn a_unit_naming_the_restriction_the_mana_spent_had_passes() {
    // The Workshop's mana is in the pool before the cast, or made and spent in the one answer that activates it.
    sol_ring(true, "C ArtifactSpells").unwrap();
    sol_ring(false, "C ArtifactSpells").unwrap();
}

#[test]
fn a_bare_unit_where_restricted_mana_was_spent_fails_its_line() {
    for (before, line) in [(true, 12), (false, 11)] {
        let f = sol_ring(before, "C").expect_err("the {C} spent was the Workshop's, restricted to artifact spells");
        assert!(
            f.message.contains(&format!("line {line}: Bot1.Hand.Sol Ring.Cast(Spend: C) names Spend: C, which no question took"))
                && f.message.contains("it spent {C} ArtifactSpells from Mishra's Workshop"),
            "{}",
            f.report
        );
    }
}

#[test]
fn a_unit_naming_a_restriction_the_mana_spent_did_not_have_fails_its_line() {
    let f = sol_ring(true, "C ArtifactAbilities").expect_err("the Workshop's mana is for artifact spells");
    assert!(f.message.contains("line 12: ") && f.message.contains("names Spend: C ArtifactAbilities, which no question took"), "{}", f.report);
}

#[test]
fn a_unit_naming_what_paid_s_can_t_be_judged() {
    let f = sol_ring(true, "C ArtifactSpells for mana").expect_err("which units paid {S} is not known");
    assert!(
        f.message.contains("line 12: ") && f.message.contains("names Spend: C ArtifactSpells for mana, which no question took") && f.message.contains("can't be judged: which of the units spent paid {S}"),
        "{}",
        f.report
    );
}

/// Sunglasses of Urza ("You may spend white mana as though it were red mana") cast with three Moxen on turn 1, then on turn
/// 3 `mox` tapped and Lightning Bolt ({R}) cast at Bot2 with `spend`: Mox Pearl's {W} pays it one way, as though it were
/// red; Mox Ruby's {R} as itself.
fn bolt_in_sunglasses(mox: &str, spend: &str) -> Result<(), ScriptFailure> {
    let text = format!(
        "[Bot1 Deck]\nMox Pearl\nMox Jet\nMox Ruby\nSunglasses of Urza\nLightning Bolt\nPlains x15\n\n[Bot2 Deck]\nIsland x20\n\n[Actions]\nBot1.Hand.Mox Pearl.Cast\nBot1.Hand.Mox Jet.Cast\nBot1.Hand.Mox Ruby.Cast\nBot1.Battlefield.Mox Pearl.Activate\nBot1.Battlefield.Mox Jet.Activate\nBot1.Battlefield.Mox Ruby.Activate\nBot1.Hand.Sunglasses of Urza.Cast\nBot1.Pass\nBot2.Pass\n[T3 Bot1.Main1]\nBot1.Battlefield.{mox}.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2; Spend: {spend})\nBot1.Pass\nBot2.Pass\n\n[Expect]\nBot2.Life = 17\n"
    );
    run(&GameScript::parse(&text, "unread-spend-restriction").unwrap()).map(|_| ())
}

#[test]
fn a_unit_of_a_type_the_payment_may_spend_as_another_can_t_be_judged() {
    let f = bolt_in_sunglasses("Mox Pearl", "W as R").expect_err("what the unit was spent as is not known");
    assert!(
        f.message.contains("names Spend: W as R, which no question took") && f.message.contains("can't be judged: {W} may be spent as though it were {R} in this payment"),
        "{}",
        f.report
    );
    // A bare `W` says it was spent as white, which can't be told either while the Sunglasses let it be spent as red.
    let f = bolt_in_sunglasses("Mox Pearl", "W").expect_err("what the unit was spent as is not known");
    assert!(f.message.contains("names Spend: W, which no question took") && f.message.contains("can't be judged: {W} may be spent as though it were {R}"), "{}", f.report);
}

#[test]
fn a_unit_of_a_type_no_rule_lets_be_spent_as_another_is_judged() {
    // The Sunglasses let white be spent as red, not red as anything: Mox Ruby's {R} was spent as itself.
    bolt_in_sunglasses("Mox Ruby", "R").unwrap();
    let f = bolt_in_sunglasses("Mox Ruby", "R as W").expect_err("nothing lets red be spent as white");
    assert!(f.message.contains("names Spend: R as W, which no question took") && f.message.contains("but nothing let {R} be spent as though it were {W}"), "{}", f.report);
}

/// Mycosynth Lattice ("Players may spend mana as though it were mana of any color") cast on turn 1 with Black Lotus and
/// three Moxen, then on turn 3 Mox Pearl tapped and Lightning Bolt ({R}) cast at Bot2 with `spend` (line 29): the {W} pays
/// it one way - or, with `jet`, Mox Jet's {B} floating too, the payment asks which pays.
fn bolt_under_lattice_with(jet: bool, spend: &str) -> Result<(), ScriptFailure> {
    let jet = if jet { "Bot1.Battlefield.Mox Jet.Activate\n" } else { "" };
    let text = format!(
        "[Bot1 Deck]\nBlack Lotus\nMox Jet\nMox Emerald\nMox Sapphire\nMox Pearl\nMycosynth Lattice\nLightning Bolt\nPlains x13\n\n[Bot2 Deck]\nIsland x20\n\n[Actions]\nBot1.Hand.Black Lotus.Cast\nBot1.Hand.Mox Jet.Cast\nBot1.Hand.Mox Emerald.Cast\nBot1.Hand.Mox Sapphire.Cast\nBot1.Hand.Mox Pearl.Cast\nBot1.Battlefield.Black Lotus.Activate(Color: Blue)\nBot1.Battlefield.Mox Jet.Activate\nBot1.Battlefield.Mox Emerald.Activate\nBot1.Battlefield.Mox Sapphire.Activate\nBot1.Hand.Mycosynth Lattice.Cast\nBot1.Pass\nBot2.Pass\n[T3 Bot1.Main1]\nBot1.Battlefield.Mox Pearl.Activate\n{jet}Bot1.Hand.Lightning Bolt.Cast(Bot2; Spend: {spend})\nBot1.Pass\nBot2.Pass\n\n[Expect]\nBot2.Life = 17\n"
    );
    run(&GameScript::parse(&text, "unread-spend-restriction").unwrap()).map(|_| ())
}

fn bolt_under_lattice(spend: &str) -> Result<(), ScriptFailure> {
    bolt_under_lattice_with(false, spend)
}

#[test]
fn mana_spent_as_though_of_any_color_is_named_by_its_own_type() {
    // Asked which mana pays, the payment offers the {W} as itself, never as red: that is how a unit names it.
    bolt_under_lattice_with(true, "W").unwrap();
    let f = bolt_under_lattice_with(true, "W as R").expect_err("the payment offers no white as red");
    assert!(f.message.contains("Spend: names") && f.message.contains("but the pool mana offered is"), "{}", f.report);
    // The Lattice's payment views the {R} as generic (`AnyMana::view`): the {W} is spent as itself, and offered so when the
    // payment asks.
    bolt_under_lattice("W").unwrap();
    let f = bolt_under_lattice("W as R").expect_err("no rule lets white be spent as red in particular");
    assert!(
        f.message.contains("line 29: Bot1.Hand.Lightning Bolt.Cast(Bot2; Spend: W as R) names Spend: W as R, which no question took")
            && f.message.contains("but nothing let {W} be spent as though it were {R} in this payment"),
        "{}",
        f.report
    );
}

/// Outrageous Robbery (X = 1) exiles Bot2's top card, Lightning Helix ({R}{W}), face down for Bot1, who casts it with two
/// Mox Jets' {B}{B} and `spend`: "you may spend mana as though it were mana of any type to cast it" (CR 609.4b).
fn robbed_helix(spend: &str) -> Result<(), ScriptFailure> {
    let text = format!(
        "[Bot1 Deck]\nMox Jet\nMox Jet\nMox Jet\nMox Jet\nMox Jet\nOutrageous Robbery\nSwamp x14\n\n[Bot2 Deck]\nIsland x8\nLightning Helix\nIsland x11\n\n[Actions]\nBot1.Hand.Mox Jet.Cast\nBot1.Hand.Mox Jet.Cast\nBot1.Hand.Mox Jet.Cast\nBot1.Hand.Mox Jet.Cast\nBot1.Hand.Mox Jet.Cast\n[T3 Bot1.Main1]\nBot1.Battlefield.Mox Jet#1.Activate\nBot1.Battlefield.Mox Jet#2.Activate\nBot1.Battlefield.Mox Jet#3.Activate\nBot1.Hand.Outrageous Robbery.Cast(Bot2; X: 1)\nBot1.Pass\nBot2.Pass\nBot1.Battlefield.Mox Jet#4.Activate\nBot1.Battlefield.Mox Jet#5.Activate\nBot1.Exile.Lightning Helix.Cast(Bot2; Spend: {spend})\nBot1.Pass\nBot2.Pass\n\n[Expect]\nBot2.Life = 17\n"
    );
    run(&GameScript::parse(&text, "unread-spend-restriction").unwrap()).map(|_| ())
}

#[test]
fn mana_a_permission_lets_be_spent_as_though_of_any_type_is_named_by_its_own_type() {
    robbed_helix("B, B").unwrap();
    let f = robbed_helix("B as R, B as W").expect_err("the permission lets no type be spent as another in particular");
    assert!(f.message.contains("names Spend: B as R, which no question took") && f.message.contains("but nothing let {B} be spent as though it were {R}"), "{}", f.report);
}
