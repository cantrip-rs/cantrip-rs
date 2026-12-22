use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{destroy_target_no_regen, kicker, targets};
use cantrip_oracle as oracle;

/// "Target nonblack creature" (CR 115.1). "Black" is a word of the spell's text (CR 612.2).
fn nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && {
        let c = q.chars(id);
        c.is(CardType::Creature) && !c.colors.has(q.words(asker.source).color(Color::Black))
    })
}

/// "Destroy target nonblack creature. It can't be regenerated." (CR 701.8a, 701.19c).
fn destroy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target_no_regen(g, item, 0);
    Ok(())
}

/// "Buyback—Pay 4 life. (You may pay 4 life in addition to any other costs as you cast this spell. If you do, put this card
/// into your hand as it resolves.)" (CR 702.27a, 118.8): a non-mana buyback cost, paid with the other costs.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonblack_creature)], destroy_it),
    optional_cost: Some(kicker::non_mana(life(4))),
    labels: &["Cast without buyback", "Buyback\u{2014}Pay 4 life"],
    replacements: &[BUYBACK],
    ..oracle::SLAUGHTER
};
