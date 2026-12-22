use cantrip_api::*;
use cantrip_mechanics::amass::amass;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Amass Zombies X, where X is the number of instant and sorcery cards in your graveyard." (CR 701.47a): this spell is on the
/// stack as it resolves, not in the graveyard, so it does not count itself.
fn amass_per_instant_and_sorcery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = effects::instant_and_sorcery_cards_in_graveyard(g, item.controller);
    amass(g, item.controller, item.object, &tokens::ZOMBIE_ARMY, Subtype::Zombie, x)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], amass_per_instant_and_sorcery),
    ..oracle::INVADE_THE_CITY
};
