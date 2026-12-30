use cantrip_api::*;
use cantrip_mechanics::{hand, triggers};
use cantrip_oracle as oracle;

/// "You may put a Dragon creature card from your hand onto the battlefield tapped and attacking." (CR 508.4, 608.2d): it attacks what
/// its controller chooses, without having been declared as an attacker. The word Dragon is read through this card's text (CR 612.2).
fn put_a_dragon_onto_the_battlefield_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    hand::may_put_onto_battlefield_attacking(g, item.controller, item.object, |g, card| {
        let chars = g.chars(card);
        chars.is(CardType::Creature) && chars.has_subtype(dragon)
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::this_attacks_having_attacked_with_total_power_six),
        put_a_dragon_onto_the_battlefield_attacking,
        "Pack tactics \u{2014} Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, you may put a Dragon creature card from your hand onto the battlefield tapped and attacking.",
    )],
    ..oracle::MINION_OF_THE_MIGHTY
};
