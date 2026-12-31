use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each opponent sacrifices a creature of their choice. If you control a Liliana planeswalker, each opponent also discards a
/// card." (CR 701.21a, 701.9a, 101.4, 608.2c): every opponent's creature goes at once, then, asked as the spell resolves and
/// after that, each discards together - one who could sacrifice nothing too (the rulings). Liliana is a planeswalker type
/// (CR 205.3j), so a permanent with it is a Liliana planeswalker.
fn lilianas_triumph(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_sacrifices_creatures::<1>(g, item)?;
    g.end_sentence();
    if g.permanents_of(item.controller).into_iter().any(|id| g.chars(id).has_subtype(Subtype::Liliana)) {
        effects::each_opponent_discards_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], lilianas_triumph), ..oracle::LILIANAS_TRIUMPH };
