use cantrip_api::*;
use cantrip_mechanics::{delirium, effects, tokens};
use cantrip_oracle as oracle;

/// "Exile all creatures. Delirium \u{2014} Create a 4/4 white Angel creature token with flying if there are four or more card
/// types among cards in your graveyard." The delirium check is made as the spell resolves, after the exile.
fn exile_all_creatures_then_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_all_creatures(g);
    g.end_sentence();
    if delirium(g, item.controller) {
        tokens::create(g, item.controller, &tokens::WHITE_FLYING_ANGEL, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_all_creatures_then_angel),
    ..oracle::DESCEND_UPON_THE_SINFUL
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_ANGEL];
