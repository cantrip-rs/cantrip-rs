use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 and gains vigilance and haste until end of turn." (CR 611.2a, 608.2b): the target, if still legal,
/// pumped and given both as one instruction.
fn pump_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain_keywords(g, item, 2, 0, &[Keyword::Vigilance, Keyword::Haste])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{R}{W}, {T}"), pump_and_gain, "{R}{W}, {T}: Target creature gets +2/+0 and gains vigilance and haste until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::SLAYERS_STRONGHOLD
};
