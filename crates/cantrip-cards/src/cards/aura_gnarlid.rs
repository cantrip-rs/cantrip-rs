use cantrip_api::*;
use cantrip_mechanics::{combat::power_less_than_its_cant_block_it, statics::itself};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each Aura on the battlefield." (CR 613.4c): every Aura on the battlefield, whoever controls it.
fn plus_one_for_each_aura_on_the_battlefield(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let aura = q.words(source).subtype(Subtype::Aura);
    let n = q.state().battlefield().iter().filter(|&&id| q.chars(id).has_subtype(aura)).count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_for_each_aura_on_the_battlefield,
        "This creature gets +1/+1 for each Aura on the battlefield.",
    )],
    block_rules: &[power_less_than_its_cant_block_it],
    ..oracle::AURA_GNARLID
};
