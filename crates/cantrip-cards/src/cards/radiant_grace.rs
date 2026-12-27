use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, replacements, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Return this card to the battlefield transformed under your control attached to target opponent" (CR 712.11a, 303.4i): the Aura as
/// the card it became in its owner's graveyard after the creature it enchanted left (CR 400.7f), if it is still there. Nothing if the
/// opponent is no longer a legal target (CR 608.2b).
fn return_this_attached_to_target_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Target::Object(creature), Some(opponent)) = (item.subject, targets::player(g, item, 0)) else { return Ok(()) };
    for card in g.found_aura_after_enchanted_left(item.object, creature) {
        g.put_onto_battlefield_transformed_attached(card, item.controller, Target::Player(opponent))?;
    }
    Ok(())
}

/// "Creatures enchanted player controls enter tapped" (CR 614.1d, 614.12): a creature, as it would exist on the battlefield, that
/// would enter untapped under the control of the player this Aura is attached to.
fn creature_enchanted_player_controls_enters(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Battlefield)
        && !z.tapped
        && q.obj(asker.source).attached_player == Some(z.controller)
        && q.chars(z.object).is(CardType::Creature))
}

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        creature_enchanted_player_controls_enters,
        replacements::opponents_enter_tapped_apply,
        "Creatures enchanted player controls enter tapped.",
    )],
    ..oracle::RADIANT_RESTRAINTS
};

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_vigilance, "Enchanted creature gets +1/+0 and has vigilance."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 0>, "Enchanted creature gets +1/+0 and has vigilance.").continues(),
    ],
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_this_attached_to_target_opponent,
        "When enchanted creature dies, return this card to the battlefield transformed under your control attached to target opponent.",
    )
    .targets(&[targets::OPPONENT])],
    back: Some(&BACK),
    ..oracle::RADIANT_GRACE
};
