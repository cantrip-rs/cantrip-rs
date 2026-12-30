use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature gains your choice of flying, deathtouch, or lifelink until end of turn." (CR 608.2d, 611.2a, 702.9, 702.2, 702.15).
fn gain_a_keyword(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_your_choice_until_end_of_turn(g, item, &CARD, item.object, &[Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), gain_a_keyword, "{1}: This creature gains your choice of flying, deathtouch, or lifelink until end of turn.")],
    labels: &["Flying", "Deathtouch", "Lifelink"],
    ..oracle::ASSASSIN_INITIATE
};
