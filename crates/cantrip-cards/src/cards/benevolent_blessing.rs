use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::mana::aura_enters_choosing_a_color;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Enchanted creature has protection from the chosen color. This effect doesn't remove Auras and Equipment you control that are already
/// attached to it" (CR 702.16p, layer 6): attached as this Aura became attached to it or phased in there (CR 702.26b), itself among them, and controlled now by its
/// controller (CR 109.5, 611.3a). The color chosen as it entered (CR 607.2d) is no color word (CR 612.2); with none chosen it gives
/// nothing.
fn protection_from_the_chosen_color(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let chosen = view.state().chosen_color(view.linked_to(source));
    if let (Some(color), Some(creature)) = (chosen, view.state().obj(source).attached_to) {
        let since = view.history().attached_since(source, creature);
        chars.protect_sparing(ColorSet::of(color), TypeSet::NONE, Spares::Already { since, controller: view.controller(source) });
    }
}

pub static CARD: CardDef = CardDef {
    // "Enchant creature" (CR 702.5a, 303.4a).
    enchant: Some(targets::CREATURE),
    enters: Some(aura_enters_choosing_a_color),
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        protection_from_the_chosen_color,
        "Enchanted creature has protection from the chosen color. This effect doesn't remove Auras and Equipment you control that are already attached to it.",
    )],
    ..oracle::BENEVOLENT_BLESSING
};
