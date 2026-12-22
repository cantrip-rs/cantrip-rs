use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_oracle as oracle;

/// "Evincar's Justice deals 2 damage to each creature and each player." (CR 120.3, 120.3e): the damage is dealt at once to
/// every creature on the battlefield and every player.
/// "Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::damage_each_creature_and_player::<2>),
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::EVINCARS_JUSTICE
};
