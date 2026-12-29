use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each other Squirrel on the battlefield." (CR 613.4c): every player's, creatures or not;
/// "Squirrel" is a word of the Mob's text (CR 612.2).
fn plus_one_for_each_other_squirrel(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let squirrel = q.words(source).subtype(Subtype::Squirrel);
    let others = q.state().battlefield().iter().filter(|&&id| id != source && q.chars(id).has_subtype(squirrel)).count() as i32;
    chars.power = chars.power.map(|v| v + others);
    chars.toughness = chars.toughness.map(|v| v + others);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_for_each_other_squirrel,
        "This creature gets +1/+1 for each other Squirrel on the battlefield.",
    )],
    ..oracle::SQUIRREL_MOB
};
