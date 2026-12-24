use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];

/// Each mode is chosen on its own (CR 700.2); neither has a target. Entwined, the Goblins come first (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(tokens::create_goblins::<3>, "Create three 1/1 red Goblin creature tokens."),
    mode(
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Haste]).0 }>,
        "Creatures you control get +1/+1 and gain haste until end of turn.",
    ),
]);

/// "Entwine {2}{R}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}{R}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2}{R} (choose both)"],
    ..oracle::GOBLIN_WAR_PARTY
};
