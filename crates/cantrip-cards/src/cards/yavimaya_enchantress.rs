use cantrip_api::*;
use cantrip_mechanics::statics::itself;
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each enchantment on the battlefield." (CR 613.4c): every enchantment on the battlefield, whoever
/// controls it, this one included when it is an enchantment.
fn plus_one_for_each_enchantment_on_the_battlefield(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let n = q.state().battlefield().iter().filter(|&&id| q.chars(id).is(CardType::Enchantment)).count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_for_each_enchantment_on_the_battlefield,
        "This creature gets +1/+1 for each enchantment on the battlefield.",
    )],
    ..oracle::YAVIMAYA_ENCHANTRESS
};
