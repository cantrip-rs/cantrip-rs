use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];

/// "Target player creates a 2/2 black Zombie creature token." The player who creates the token is the target, not you
/// (CR 701.7a); a target no longer legal does nothing (CR 608.2b).
fn target_player_creates_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, player, &tokens::ZOMBIE, 1)?;
    Ok(())
}

/// Each mode is chosen on its own (CR 700.2). Entwined, the token comes first (CR 702.42b), and a target no longer
/// legal takes only its own part with it (CR 608.2b).
static MODAL: ModalDef = entwine::modal(&[
    mode(target_player_creates_a_zombie, "Target player creates a 2/2 black Zombie creature token.").targets(&[targets::PLAYER]),
    mode(effects::return_first_target_to_hand, "Return target creature card from your graveyard to your hand.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
]);

/// "Entwine {2}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2} (choose both)"],
    ..oracle::GRAVEDIG
};
