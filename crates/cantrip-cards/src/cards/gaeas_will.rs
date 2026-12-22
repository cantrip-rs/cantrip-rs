use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

/// "Until end of turn, you may play lands and cast spells from your graveyard. If a card would be put into your graveyard from
/// anywhere this turn, exile that card instead." The same two effects as Yawgmoth's Will (CR 611.2, 614.1a).
pub static CARD: CardDef = CardDef {
    spell: super::yawgmoths_will::CARD.spell,
    granted_replacements: super::yawgmoths_will::CARD.granted_replacements,
    abilities: &[suspend::ability(mana("{G}"), "Suspend 4\u{2014}{G}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{G}") }),
    ..oracle::GAEAS_WILL
};
