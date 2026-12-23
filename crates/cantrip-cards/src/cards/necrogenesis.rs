use cantrip_api::*;
use cantrip_mechanics::{exile_target, targets, tokens};
use cantrip_oracle as oracle;

/// "{2}: Exile target creature card from a graveyard. Create a 1/1 green Saproling creature token." The Saproling is made only
/// if the card is exiled: with its target gone as the ability resolves, the ability does nothing (CR 608.2b; the 2008-10-01 ruling).
fn exile_and_make_a_saproling(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if exile_target(g, item, 0) {
        tokens::create_a_saproling(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), exile_and_make_a_saproling, "{2}: Exile target creature card from a graveyard. Create a 1/1 green Saproling creature token.")
        .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::NECROGENESIS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
