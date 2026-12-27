use cantrip_api::*;
use cantrip_mechanics::{effects, spree, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature becomes a white Rabbit with base power and toughness 0/1." With the target gone the mode does
/// nothing (CR 608.2b).
fn creature_becomes_a_white_rabbit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = targets::object(g, item, 0);
    effects::become_until_end_of_turn(g, item, creature.as_slice(), ColorSet::of(Color::White), Subtype::Rabbit, 0, 1);
    Ok(())
}

const MODES: &[ModeDef] = &[
    mode(
        creature_becomes_a_white_rabbit,
        "+ {1} \u{2014} Until end of turn, target creature becomes a white Rabbit with base power and toughness 0/1.",
    )
    .targets(&[targets::CREATURE])
    .cost(mana("{1}")),
    mode(effects::first_target_player_draws::<2>, "+ {3} \u{2014} Target player draws two cards.").targets(&[targets::PLAYER]).cost(mana("{3}")),
];

static MODAL: ModalDef = spree::modal(MODES);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::METAMORPHIC_BLAST };
