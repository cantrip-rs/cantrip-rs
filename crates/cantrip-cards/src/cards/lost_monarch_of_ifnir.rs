use cantrip_api::*;
use cantrip_mechanics::{afflict, lands, library, select, statics, triggers::YOUR_SECOND_MAIN_PHASE};
use cantrip_oracle as oracle;

/// "If a player was dealt combat damage by a Zombie this turn" (CR 603.4, 510.2): any player, by a Zombie anyone controlled, as it
/// was when it dealt the damage.
fn a_zombie_dealt_combat_damage_to_a_player_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let zombie = q.words(asker.source).subtype(Subtype::Zombie);
    q.history().damage_dealt().any(|d| d.combat && matches!(d.target, Target::Player(_)) && d.chars(q).has_subtype(zombie))
}

fn mill_three_then_may_return_a_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card(g, item, 3, select::CREATURE_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        afflict::trigger::<3>("Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)"),
        triggered(YOUR_SECOND_MAIN_PHASE, mill_three_then_may_return_a_creature_card, "At the beginning of your second main phase, if a player was dealt combat damage by a Zombie this turn, mill three cards, then you may return a creature card from your graveyard to your hand.")
            .condition(a_zombie_dealt_combat_damage_to_a_player_this_turn),
    ],
    delayed: &[afflict::trigger::<3>("Afflict 3")],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>,
        statics::grant_delayed_ability,
        "Other Zombies you control have afflict 3.",
    )],
    ..oracle::LOST_MONARCH_OF_IFNIR
};
