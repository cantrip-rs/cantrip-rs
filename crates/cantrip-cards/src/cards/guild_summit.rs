use cantrip_api::*;
use cantrip_mechanics::combat::tap_any_number_you_control;
use cantrip_mechanics::triggers::{self, of_subtype_you_control_enters};
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "You may tap any number of untapped Gates you control. Draw a card for each Gate tapped this way." (CR 701.26a, 121.1)
fn may_tap_any_number_of_gates_draw_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped = tap_any_number_you_control(g, item, |q, _, id| q.chars(id).has_subtype(Subtype::Gate))?;
    effects::draw(g, item, tapped)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_tap_any_number_of_gates_draw_for_each,
            "When this enchantment enters, you may tap any number of untapped Gates you control. Draw a card for each Gate tapped this way.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, of_subtype_you_control_enters::<{ lands::sub(Subtype::Gate) }>),
            effects::draw_a_card,
            "Whenever a Gate you control enters, draw a card.",
        ),
    ],
    ..oracle::GUILD_SUMMIT
};
