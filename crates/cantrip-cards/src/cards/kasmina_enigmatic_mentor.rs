use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, tokens};
use cantrip_oracle as oracle;

/// "Spells your opponents cast that target a creature or planeswalker you control cost {2} more to cast" (CR 601.2f).
fn spells_cost_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Spell(_) = costed else { return CostDelta::NONE };
    cost_reduction::more_if_an_opponent_targets_your::<2>(q, source, player, targets, |_, _, chars| {
        chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)
    })
}

static WIZARD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Wizard)
};

fn create_a_wizard_and_loot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WIZARD, 1)?;
    g.end_sentence();
    effects::loot(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        loyalty(-2),
        create_a_wizard_and_loot,
        "\u{2212}2: Create a 2/2 blue Wizard creature token. Draw a card, then discard a card.",
    )],
    cost_changes: &[spells_cost_more],
    ..oracle::KASMINA_ENIGMATIC_MENTOR
};

pub static EXTRA: &[&CardDef] = &[&WIZARD];
