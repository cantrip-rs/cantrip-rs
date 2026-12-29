use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Untap target creature. It gets +2/+2 until end of turn. If this spell was kicked, that creature gets +4/+4 until end of turn
/// instead." The untap happens first; the kicked bonus is the only pump (CR 608.2c).
fn gift(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        effects::untap_target_creature_and_it_gets::<4, 4>(g, item)
    } else {
        effects::untap_target_creature_and_it_gets::<2, 2>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}")),
    spell: spell(&[targets::CREATURE], gift),
    ..oracle::GIFT_OF_GROWTH
};
