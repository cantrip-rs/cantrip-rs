use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as you control at least three other snow permanents" (CR 611.3a, 205.4g): permanents its controller controls, this
/// creature not among them, snow as layer 4 left them.
fn itself_with_three_other_snow_permanents(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let you = q.controller(source);
    let others = q.state().battlefield().iter().filter(|&&id| id != source && q.controller(id) == you && q.chars(id).supertypes.snow);
    affected == source && others.count() >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this creature enters, draw a card.")],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_three_other_snow_permanents,
        statics::have_deathtouch,
        "This creature has deathtouch as long as you control at least three other snow permanents.",
    )],
    ..oracle::ICE_FANG_COATL
};
