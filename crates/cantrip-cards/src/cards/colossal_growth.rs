use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn. If this spell was kicked, instead that creature gets +4/+4 and gains
/// trample and haste until end of turn." One effect, so a kicked spell gives the larger bonus and both keywords only (CR 608.2c).
fn colossal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        g.one_instruction(&mut |g| {
            effects::target_creature_gets_and_gains_trample::<4, 4>(g, item)?;
            effects::targets_gain(g, item, Keyword::Haste)
        })
    } else {
        effects::target_creature_gets::<3, 3>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{R}")),
    spell: spell(&[targets::CREATURE], colossal),
    ..oracle::COLOSSAL_GROWTH
};
