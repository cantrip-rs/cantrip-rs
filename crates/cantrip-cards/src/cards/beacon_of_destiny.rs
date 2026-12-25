use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements};
use cantrip_oracle as oracle;

/// The source is chosen as the ability resolves (CR 609.7a).
fn take_the_next_hit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    redirection::chosen_source_this_turn(g, item, 0, Target::Player(item.controller), Target::Object(item.object))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, take_the_next_hit,
        "{T}: The next time a source of your choice would deal damage to you this turn, that damage is dealt to this creature instead.")],
    granted_replacements: &[redirection::next_time(replacements::damage_from_chosen_source,
        "The next time a source of your choice would deal damage to you this turn, that damage is dealt to this creature instead.")],
    ..oracle::BEACON_OF_DESTINY
};
