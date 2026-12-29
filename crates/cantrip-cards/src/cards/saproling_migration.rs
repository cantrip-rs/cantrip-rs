use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 1/1 green Saproling creature tokens. If this spell was kicked, create four of those tokens instead." (CR 111.1,
/// 702.33d): four if the spell was kicked (`item.kicked`), two if not.
fn create_two_or_four_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = if item.kicked > 0 { 4 } else { 2 };
    tokens::create(g, item.controller, &tokens::SAPROLING, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{4}")),
    spell: spell(&[], create_two_or_four_saprolings),
    ..oracle::SAPROLING_MIGRATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
