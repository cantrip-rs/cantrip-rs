use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent activates an ability of a creature or land that isn't a mana ability" (CR 602.2, 605.1a, 603.2): a
/// permanent's ability, so not one of a card in a hand or graveyard, nor of a noncreature, nonland permanent even where the
/// ability makes it a creature (the rulings).
fn opponent_activates_ability_of_creature_or_land(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::opponent_activates_ability_of_a(q, me, event, &[CardType::Creature, CardType::Land])
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, opponent_activates_ability_of_creature_or_land),
        effects::may_draw_a_card,
        "Whenever an opponent activates an ability of a creature or land that isn't a mana ability, you may draw a card.",
    )],
    ..oracle::RUNIC_ARMASAUR
};
