use cantrip_api::*;
use cantrip_mechanics::effects::enters_with_a_chosen_name;
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_oracle as oracle;

/// "As this enchantment enters, choose a nonbasic land card name." (CR 614.12a, 201.4a)
fn choose_a_nonbasic_land_name(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    enters_with_a_chosen_name(g, entering, NameKind { other_than_basic_land: true, ..NameKind::LAND })
}

/// "Lands your opponents control with the chosen name" (CR 109.2, 201.2a).
fn opponents_land_with_the_name(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Land)
        && view.state().opponents(view.controller(source)).any(|p| p == view.controller(affected))
        && view.state().chosen_card(view.linked_to(source)).is_some_and(|name| chars.name == view.cards().get(name).name)
}

/// "Lose all land types" (CR 613.1d, 205.3i). No basic land type is set, so CR 305.7 does not apply: the abilities are lost
/// in layer 6. Supertypes and card types stay.
fn no_land_types(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.minus(SubtypeSet::LAND_TYPES);
}

/// "... lose all ... abilities, and they gain "{T}: Add one mana of any color."" (CR 613.1f): the loss, then the gain. The
/// loss takes the intrinsic mana ability (CR 305.6) of a basic land type another effect adds too, which is no layer 6 addition.
fn only_any_color(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.lose_all_abilities();
    has_delayed_ability::<0>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_a_nonbasic_land_name),
    statics: &[
        static_ability(Layer::Type, opponents_land_with_the_name, no_land_types, "Lands your opponents control with the chosen name lose all land types."),
        // One effect in layers 4 and 6 (CR 613.6).
        StaticDef {
            apply: only_any_color,
            ..loses_all_abilities(opponents_land_with_the_name, "Lands your opponents control with the chosen name lose all abilities and gain \"{T}: Add one mana of any color.\"")
        }
        .continues(),
    ],
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    ..oracle::ALPINE_MOON
};
