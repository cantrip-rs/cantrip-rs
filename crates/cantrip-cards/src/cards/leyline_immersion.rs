use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::triggers::ward;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Add five mana in any combination of colors" (CR 106.1b). "Spend this mana only to cast spells" is the ability's
/// restriction (`only_for`, CR 106.6).
fn add_five(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    mana::add_in_any_combination(g, asker, ColorSet(0b11111), 5)
}

/// "Has ward {2} and '...'": the two abilities the enchanted creature is given (CR 613.1f).
fn have_ward_and_the_mana_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    has_delayed_ability::<0>(view, source, chars);
    has_delayed_ability::<1>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LEGENDARY_CREATURE),
    delayed: &[
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        mana_ability(
            TAP,
            add_by(add_five).yields_any(5).only_for(ManaRestriction::SPELLS),
            "{T}: Add five mana in any combination of colors. Spend this mana only to cast spells.",
        ),
    ],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        have_ward_and_the_mana_ability,
        "Enchanted creature has ward {2} and \"{T}: Add five mana in any combination of colors. Spend this mana only to cast spells.\"",
    )],
    ..oracle::LEYLINE_IMMERSION
};
