use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers, werewolves};
use cantrip_oracle as oracle;

static TRANSFORM_IT: Question =
    Question::new("TransformEnteringWerewolf", "transform that Werewolf?", "Turn the Werewolf that entered to its other face", "Transform", "Don't transform");

/// "Whenever a Werewolf you control enters, you may transform it." (CR 701.27a, 608.2d): "it" is the Werewolf that entered,
/// and nothing is asked once it has left (CR 400.7). Each Vildin-Pack Alpha may transform it again (ruling 2025-01-24).
fn may_transform_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(werewolf) = item.subject else { return Ok(()) };
    if cantrip_mechanics::targets::permanent(g, werewolf) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TRANSFORM_IT))? {
        g.transform(werewolf)?;
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Werewolf) }>),
            may_transform_it,
            "Whenever a Werewolf you control enters, you may transform it.",
        ),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::VILDIN_PACK_ALPHA
};

pub static CARD: CardDef =
    CardDef { abilities: &[werewolves::TRANSFORM_AFTER_NO_SPELLS], back: Some(&BACK), ..oracle::GEIER_REACH_BANDIT };
