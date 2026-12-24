use cantrip_api::*;
use cantrip_mechanics::{effects, statics::{self, grant_delayed_ability}};
use cantrip_oracle as oracle;

/// "White creatures you control" (CR 613.1f, layer 6): a creature the source's controller controls that is white as the
/// earlier layers made it, the color read through the words of the source's text (CR 612.2).
fn white_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && so_far.colors.has(q.words(source).color(Color::White))
}

pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP, effects::gain_life_amount::<1>, "{T}: You gain 1 life.")],
    statics: &[static_ability(
        Layer::Ability,
        white_creatures_you_control,
        grant_delayed_ability,
        "White creatures you control have \"{T}: You gain 1 life.\"",
    )],
    ..oracle::RESPLENDENT_MENTOR
};
