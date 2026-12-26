use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "Artifacts, creatures, enchantments, and lands you control" (CR 109.2, 613.1f): the emblem's controller's permanents of any
/// of those types, the ones that enter later too; a planeswalker that is none of them is not among them.
fn your_artifacts_creatures_enchantments_and_lands(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    [CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Land].iter().any(|&t| so_far.is(t))
        && q.controller(affected) == q.controller(source)
}

pub static EMBLEM: CardDef = CardDef {
    name: "Elspeth, Knight-Errant emblem",
    has_cost: false,
    text: "Artifacts, creatures, enchantments, and lands you control have indestructible.",
    statics: &[static_ability(
        Layer::Ability,
        your_artifacts_creatures_enchantments_and_lands,
        statics::have_indestructible,
        "Artifacts, creatures, enchantments, and lands you control have indestructible.",
    )],
    ..CardDef::BLANK
};

/// "−8: You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), tokens::create_a_soldier, "+1: Create a 1/1 white Soldier creature token."),
        ability(loyalty(1), effects::target_creature_gets_and_gains_flying::<3, 3>, "+1: Target creature gets +3/+3 and gains flying until end of turn.")
            .targets(&[targets::CREATURE]),
        ability(
            loyalty(-8),
            emblem,
            "\u{2212}8: You get an emblem with \"Artifacts, creatures, enchantments, and lands you control have indestructible.\"",
        ),
    ],
    ..oracle::ELSPETH_KNIGHT_ERRANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER, &EMBLEM];
