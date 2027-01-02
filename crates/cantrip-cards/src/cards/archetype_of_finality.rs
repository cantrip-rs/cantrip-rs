use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "... lose deathtouch" (CR 613.1f).
fn lose_deathtouch(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = Keywords(chars.keywords.0 & !(1 << Keyword::Deathtouch as u8));
}

/// "Creatures your opponents control lose deathtouch and can't have or gain deathtouch" (CR 113.11, 613.1f): whatever gives
/// them deathtouch gives none while this is there, whichever is older, and what a spell or ability would give them meanwhile
/// they never have.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::your_creatures, statics::have_deathtouch, "Creatures you control have deathtouch."),
        static_ability(
            Layer::Ability,
            statics::your_opponents_creatures,
            lose_deathtouch,
            "Creatures your opponents control lose deathtouch and can't have or gain deathtouch.",
        )
        .cant_have(Keywords::of(&[Keyword::Deathtouch])),
    ],
    ..oracle::ARCHETYPE_OF_FINALITY
};
