use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw cards equal to the greatest mana value among artifacts you control." (CR 202.3, 608.2h): 0 with none; an {X} of a
/// permanent is 0 (the ruling, CR 202.3e).
fn draw_the_greatest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Artifact))
        .map(|id| g.mana_value(id))
        .max()
        .unwrap_or(0);
    effects::draw(g, item, greatest)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_the_greatest), ..oracle::ONE_WITH_THE_MACHINE };
