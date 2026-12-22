use cantrip_api::*;
use cantrip_mechanics::{reconfigure, targets};
use cantrip_oracle as oracle;

/// "As long as The Reality Chip is attached to a creature" (CR 611.3a, 301.5): the permanent it is attached to is a creature now.
fn attached_to_a_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.attached_to(asker.source).is_some_and(|host| q.chars(host).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    // "You may look at the top card of your library any time. As long as The Reality Chip is attached to a creature, you may play
    // lands and cast spells from the top of your library" (CR 401.5, 305.1, 601.3).
    play_rules: &[
        PlayRule::LookAtLibraryTop,
        PlayRule::While(attached_to_a_creature, &[PlayRule::LibraryTopLands, PlayRule::LibraryTopSpells(targets::filters::any, None)]),
    ],
    abilities: &[
        reconfigure::attach(mana("{2}{U}"), "Reconfigure {2}{U} ({2}{U}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{2}{U}"), "Reconfigure {2}{U} ({2}{U}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[reconfigure::NOT_A_CREATURE_WHILE_ATTACHED],
    reconfigure: true,
    ..oracle::THE_REALITY_CHIP
};
