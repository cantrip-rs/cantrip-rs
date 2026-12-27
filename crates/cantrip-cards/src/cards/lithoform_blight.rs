use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::has_delayed_ability, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Enchanted land loses all land types" (CR 613.1d, 205.3i). It sets no basic land type, so CR 305.7 does not take the land's rules text
/// with them: its abilities are lost in layer 6, and what they do in layer 4 (Urborg, Tomb of Yawgmoth) they have done (CR 613.6).
fn no_land_types(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    if chars.is(CardType::Land) {
        chars.subtypes = chars.subtypes.minus(SubtypeSet::LAND_TYPES);
    }
}

/// "... loses all ... abilities and has "{T}: Add {C}" and "{T}, Pay 1 life: Add one mana of any color"" (CR 613.1f, layer 6): the loss,
/// then the Aura's two delayed abilities, which are therefore not lost with the rest.
fn only_the_two_mana_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.lose_all_abilities();
    has_delayed_ability::<0>(view, source, chars);
    has_delayed_ability::<1>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this Aura enters, draw a card.")],
    statics: &[
        static_ability(Layer::Type, attached_object, no_land_types, "Enchanted land loses all land types."),
        // One effect in layers 4 and 6 (CR 613.6): what other effects gave the land before is lost too.
        StaticDef {
            apply: only_the_two_mana_abilities,
            ..loses_all_abilities(attached_object, "Enchanted land loses all abilities and has \"{T}: Add {C}\" and \"{T}, Pay 1 life: Add one mana of any color.\"")
        }
        .continues(),
    ],
    delayed: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP.and(life(1)), add_any_color(1), "{T}, Pay 1 life: Add one mana of any color."),
    ],
    ..oracle::LITHOFORM_BLIGHT
};
