use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, this creature gains your choice of flying or lifelink
/// until end of turn." (CR 207.2c, 603.2, 608.2d, 611.2a, 702.9, 702.15).
fn gain_flying_or_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_your_choice_until_end_of_turn(g, item, &CARD, item.object, &[Keyword::Flying, Keyword::Lifelink])
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, gain_flying_or_lifelink, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, this creature gains your choice of flying or lifelink until end of turn.")],
    labels: &["Flying", "Lifelink"],
    ..oracle::SILVERQUILL_PLEDGEMAGE
};
