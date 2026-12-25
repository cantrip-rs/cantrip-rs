use cantrip_api::*;
use cantrip_mechanics::{lands, offering};
use cantrip_oracle as oracle;

/// "Untap all Forests and all green creatures" (CR 701.26b): every player's, all together, this one too if it is still green.
/// "Forest" and "green" are the words of this card's text, which a text-changing effect may have replaced (CR 612.1).
fn untap_all_forests_and_green_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (forest, green) = (words.subtype(Subtype::Forest), words.color(Color::Green));
    let ids: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.has_subtype(forest) || (chars.is(CardType::Creature) && chars.colors.has(green))
        })
        .collect();
    g.untap_together(&ids);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    optional_cost: Some(offering::optional(offering::of_subtype::<{ lands::sub(Subtype::Snake) }>)),
    labels: &["Cast without offering", "Snake offering: Sacrifice a Snake"],
    abilities: &[ability(
        TAP,
        untap_all_forests_and_green_creatures,
        "{T}: Untap all Forests and all green creatures. Activate only once each turn.",
    )
    .once_each_turn()],
    ..oracle::PATRON_OF_THE_OROCHI
};
