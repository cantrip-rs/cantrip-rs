use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature with power 2 or less." (CR 115.1, 608.2b, 613.1b): the creature is checked against power 2
/// or less as the spell resolves, and if it is still a legal target you gain control of it. The sentence gives no duration, so
/// the control change lasts until the end of the game (CR 611.2a), not until the end of the turn.
fn gain_control_of_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else {
        return Ok(());
    };
    g.add_effect(item.object, creature, EffectKind::Control(item.controller), Duration::Indefinite);
    Ok(())
}

/// "Surveil 3, then return a creature card from your graveyard to the battlefield." (CR 701.25, 608.2c, 608.2d, 110.2a): the surveil
/// is complete first, so a card it put into your graveyard can be the one returned (CR 608.2c). The creature card is chosen as the
/// spell resolves, not targeted (CR 608.2d), from your graveyard alone, and one is chosen whenever there is one. It enters under
/// your control, untapped.
fn surveil_then_return_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 3)?;
    library::return_a_card_from_your_graveyard_to_the_battlefield(g, item, select::creature_cards(select::as_many_as_can(1)))
}

pub static CONNIVE: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_WITH_POWER_2_OR_LESS],
        gain_control_of_it,
    ),
    ..oracle::CONNIVE
};

pub static CONCOCT: CardDef = CardDef {
    spell: spell(&[], surveil_then_return_a_creature),
    ..oracle::CONCOCT
};

pub static CARD: CardDef = CardDef { split: Some((&CONNIVE, &CONCOCT)), ..oracle::CONNIVE_CONCOCT };

pub static EXTRA: &[&CardDef] = &[&CONNIVE, &CONCOCT];
