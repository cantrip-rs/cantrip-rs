use cantrip_api::*;
use cantrip_mechanics::{effects::gain_control_untap_haste, mana, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Add two mana of any
/// one color." (CR 611.2a, 608.2c-d): the creature is taken, untapped and hasted, then the caster chooses one color for both mana.
/// With its only target illegal the spell doesn't resolve, so it adds no mana (CR 608.2b).
fn take_creature_then_add_two_of_one_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_control_untap_haste(g, item);
    g.end_sentence();
    mana::add_of_any_one_color::<2>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], take_creature_then_add_two_of_one_color), ..oracle::TRAITOROUS_GREED };
