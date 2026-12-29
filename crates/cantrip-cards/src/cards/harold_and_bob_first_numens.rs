use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, enduring, lands, targets};
use cantrip_oracle as oracle;

/// "Add three mana of any one color. You get two rad counters." (CR 106.5, 122.1i): one mana ability, all of it at once with no stack
/// (CR 605.3b), for whoever activates it, the enchanted Forest's controller.
fn three_mana_and_two_rad(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    if let Some(color) = color {
        g.add_mana(asker.controller, color.mana(), 3);
    }
    g.give_rad(asker.controller, 2);
    Ok(())
}

/// "Enchanted Forest has '{T}: Add three mana of any one color. You get two rad counters.'" (CR 303.4, 613.1f): this card's `delayed`
/// ability 0, also where the Aura is a Clone that copied this card and so was given the static ability (the ruling).
fn grant_mana_ability(view: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    if let Some(slot) = chars.abilities.iter().position(|a| a.is_none()) {
        chars.abilities[slot] = Some(AbilityRef::delayed(view.cards().id_of(&CARD), 0));
    }
}

/// "It's an Aura enchantment with enchant Forest you control and [the static ability below]. Harold and Bob loses all other
/// abilities": what it returns as (CR 614.12), with `delayed` ability 1, which is the static one.
static AS_AURA: EntersAs = EntersAs { aura: true, abilities: &[1], loses_other_abilities: true, ..EntersAs::NONE };

pub static CARD: CardDef = CardDef {
    becomes_aura_enchant: Some(target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Forest) }>)),
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, enduring::dies_as_a_creature),
        |g, item| effects::return_it_as(g, item, &AS_AURA),
        "When Harold and Bob dies, if it was a creature, return it to the battlefield. It's an Aura enchantment with enchant Forest you control and \"Enchanted Forest has '{T}: Add three mana of any one color. You get two rad counters.'\" Harold and Bob loses all other abilities.",
    )],
    delayed: &[
        mana_ability(TAP, add_any_color(3).by(three_mana_and_two_rad), "{T}: Add three mana of any one color. You get two rad counters."),
        granted_static_ability(Layer::Ability, attached_object, grant_mana_ability, "Enchanted Forest has \"{T}: Add three mana of any one color. You get two rad counters.\""),
    ],
    ..oracle::HAROLD_AND_BOB_FIRST_NUMENS
};
