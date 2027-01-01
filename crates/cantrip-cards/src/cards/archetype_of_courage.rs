use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "... lose first strike" (CR 613.1f, layer 6).
fn lose_first_strike(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = Keywords(chars.keywords.0 & !(1 << Keyword::FirstStrike as u8));
}

/// "Creatures your opponents control lose first strike and can't have or gain first strike" (CR 113.11, 613.1f): whatever gives
/// them first strike gives none while this is there, whichever is older, and what a spell or ability would give them meanwhile
/// they never have.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::your_creatures, statics::have_first_strike, "Creatures you control have first strike."),
        static_ability(
            Layer::Ability,
            statics::your_opponents_creatures,
            lose_first_strike,
            "Creatures your opponents control lose first strike and can't have or gain first strike.",
        )
        .cant_have(Keywords::of(&[Keyword::FirstStrike])),
    ],
    ..oracle::ARCHETYPE_OF_COURAGE
};
