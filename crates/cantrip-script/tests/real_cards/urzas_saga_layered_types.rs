//! Urza's Saga's chapter III, "search your library for an artifact card with mana cost {0} or {1}", asks what a library card
//! is as the layers make it (CR 613.1, 611.3a), not what is printed on it: under Encroaching Mycosynth's "nonland permanent
//! cards you own that aren't on the battlefield are artifacts" (the ruling: "nonland permanent cards you own in other zones
//! become artifact cards") a {0} creature card in the library is an artifact card with mana cost {0}, and may be found.
//! Encroaching Mycosynth is not in the engine, and no card that is makes a library card an artifact, so a test card does it
//! with the static ability Mycosynth would use.

use std::sync::OnceLock;

use cantrip_engine::*;
use cantrip_script::GameScript;

/// "Nonland permanent cards you own that aren't on the battlefield": a card (not a token or a copy) of its controller's,
/// in any zone but the battlefield and the stack, that is a permanent card and no land as the earlier layers have it.
fn your_nonland_permanent_cards_off_the_battlefield(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let s = q.state();
    let o = s.obj(affected);
    !matches!(o.zone.kind(), ZoneKind::Battlefield | ZoneKind::Stack | ZoneKind::Gone)
        && o.owner == s.obj(source).controller
        && !o.token
        && !o.card_copy
        && cantrip_mechanics::targets::is_permanent_card(so_far)
        && !so_far.is(CardType::Land)
}

/// The library part of Encroaching Mycosynth's ability, on a {0} artifact (CR 613.1d, layer 4).
static LIBRARY_ARTIFACTS: CardDef = CardDef {
    name: "Test Library Artifacts",
    oracle: true,
    has_cost: true,
    cost: mana("{0}"),
    types: TypeSet::of(&[CardType::Artifact]),
    text: "Nonland permanent cards you own that aren't on the battlefield are artifacts in addition to their other types.",
    statics: &[static_ability(
        Layer::Type,
        your_nonland_permanent_cards_off_the_battlefield,
        cantrip_mechanics::statics::artifact_too,
        "Nonland permanent cards you own that aren't on the battlefield are artifacts in addition to their other types.",
    )
    .everywhere()],
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&LIBRARY_ARTIFACTS])))
}

/// Bot1 plays Urza's Saga on turn 1, and `second` from its opening hand (cast, if it is the test card); on turn 5 chapter
/// III searches a library of Kobolds of Kher Keep ({0} creature), Grizzly Bears ({1}{G} creature) and Ornithopter ({0}
/// artifact), answered by `search`; `expect` is judged.
fn play(second: &str, search: &str, expect: &str) {
    let cast = if second == "Test Library Artifacts" { "Bot1.Hand.Test Library Artifacts.Cast\nBot1.Pass\n" } else { "" };
    let script = format!(
        "[Bot1 Deck]
Urza's Saga
{second}
Forest x5
Forest
Forest
Kobolds of Kher Keep
Grizzly Bears
Ornithopter
Forest x6

[Bot2 Deck]
Island x20

[Actions]
Bot1.Hand.Urza's Saga.Play
{cast}[T5 Bot1.Main1]
{search}
[T5 Bot1.Main2]

[Expect]
Bot1.Graveyard = Urza's Saga
{expect}
"
    );
    let script = GameScript::parse(&script, "urzas saga layered types").expect("parses");
    cantrip_script::run_on(&script, table()).map_err(|f| f.report).expect("plays");
}

/// CR 613.1, 611.3a: made an artifact in the library, Kobolds of Kher Keep is an artifact card with mana cost {0}, and chapter
/// III finds it; Grizzly Bears, an artifact there too, still has mana cost {1}{G} and is refused.
#[test]
fn urzas_saga_finds_a_zero_cost_creature_card_an_effect_makes_an_artifact_in_the_library() {
    play(
        "Test Library Artifacts",
        "! Bot1.Search(Grizzly Bears)\nBot1.Search(Kobolds of Kher Keep)",
        "Bot1.Battlefield.Kobolds of Kher Keep.Tapped = false",
    );
}

/// Without the effect the Kobolds are a creature card and no artifact: refused, and Ornithopter found instead.
#[test]
fn urzas_saga_refuses_the_zero_cost_creature_card_without_the_effect() {
    play("Forest", "! Bot1.Search(Kobolds of Kher Keep)\nBot1.Search(Ornithopter)", "Bot1.Battlefield.Ornithopter.Tapped = false");
}
