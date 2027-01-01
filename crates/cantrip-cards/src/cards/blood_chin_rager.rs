use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Warrior creatures you control gain menace until end of turn." (CR 611.2c, 702.111): the creatures that are Warriors as it resolves,
/// the word read through this card's text (CR 612.2).
fn warrior_creatures_gain_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let warrior = g.words(item.object).subtype(Subtype::Warrior);
    effects::creatures_you_control_where_gain(g, item, &[Keyword::Menace], |g, id| g.chars(id).has_subtype(warrior));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        warrior_creatures_gain_menace,
        "Whenever this creature attacks, Warrior creatures you control gain menace until end of turn.",
    )],
    ..oracle::BLOOD_CHIN_RAGER
};
