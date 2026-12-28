use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +2/+2 for each other enchantment on the battlefield." (CR 613.4c): every player's enchantments,
/// read as the earlier layers made them, this Aura not among them.
fn plus_two_for_each_other_enchantment(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let others = view.state().battlefield().iter().filter(|&&id| id != source && view.chars(id).is(CardType::Enchantment)).count() as i32;
    chars.power = chars.power.map(|v| v + 2 * others);
    chars.toughness = chars.toughness.map(|v| v + 2 * others);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_two_for_each_other_enchantment,
        "Enchanted creature gets +2/+2 for each other enchantment on the battlefield.",
    )],
    ..oracle::ANCESTRAL_MASK
};
