use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may discard a card. If you do, create a 2/2 black Zombie creature token." (CR 701.9, 111.1): the
/// optional discard is chosen as the trigger resolves; the Zombie is created only if a card was in fact discarded.
fn discard_for_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        tokens::create_zombies::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, discard_for_zombie, "When this creature enters, you may discard a card. If you do, create a 2/2 black Zombie creature token."),
        // "{1}{B}, {T}, Exile a creature card from your graveyard: Each opponent loses 2 life." (CR 119.3, 602.2b): the exiled creature
        // card is part of the cost, so the ability is not offered while no creature card is in the graveyard.
        ability(
            cost("{1}{B}, {T}").and(exile_from_graveyard_of(1, filters::creature)),
            effects::each_opponent_loses_2_life,
            "{1}{B}, {T}, Exile a creature card from your graveyard: Each opponent loses 2 life.",
        ),
    ],
    ..oracle::RANK_OFFICER
};

/// The Zombie token the first ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
