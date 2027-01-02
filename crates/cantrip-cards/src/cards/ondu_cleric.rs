use cantrip_api::*;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

/// "You may gain life equal to the number of Allies you control." (CR 608.2d, 608.2h, 119.3): the choice is made as the
/// ability resolves, offered only to a player who can gain life (CR 119.7), and the Allies are counted then (the ruling),
/// "Ally" read through the words of the text (CR 612.2).
fn may_gain_a_life_per_ally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.can_gain_life(you) && effects::ask_may(g, you, item.object, Purpose::Optional)? {
        let ally = g.words(item.object).subtype(Subtype::Ally);
        let allies = permanents_with_subtype_you_control(g, you, ally);
        g.gain_life(you, allies as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        may_gain_a_life_per_ally,
        "Whenever this creature or another Ally you control enters, you may gain life equal to the number of Allies you control.",
    )],
    ..oracle::ONDU_CLERIC
};
