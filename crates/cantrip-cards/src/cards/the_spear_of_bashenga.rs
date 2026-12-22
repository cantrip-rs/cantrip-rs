use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{effects, monarch, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever equipped creature attacks the monarch" (CR 508.1b, 726.1), about that player: whoever is the monarch as attackers are
/// declared, and not a planeswalker they control.
fn equipped_creature_attacks_the_monarch(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if q.attached_to(source) == Some(*attacker) && q.state().player(*p).monarch => {
            Fired::about(Target::Player(*p))
        }
        _ => None,
    }
}

/// "Target tapped nonland permanent that player controls."
fn tapped_nonland_permanent_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && q.obj(id).tapped && !q.chars(id).is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::become_monarch,
            "When The Spear of Bashenga enters, if there is no monarch, you become the monarch.",
        )
        .condition(monarch::there_is_no_monarch),
        triggered(
            when(EventMask::ATTACKS, equipped_creature_attacks_the_monarch),
            effects::destroy_first_target,
            "Whenever equipped creature attacks the monarch, destroy target tapped nonland permanent that player controls.",
        )
        .targets(&[target(tapped_nonland_permanent_that_player_controls)]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_vigilance, "Equipped creature gets +2/+2 and has vigilance."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2 and has vigilance.").continues(),
    ],
    ..oracle::THE_SPEAR_OF_BASHENGA
};
