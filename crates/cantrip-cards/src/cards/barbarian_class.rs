use cantrip_api::*;
use cantrip_mechanics::{class, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "If you would roll one or more dice" (CR 614.1a, 706.6): this Class's controller. The rest, one die more and the lowest ignored, is
/// `DiceRule`'s.
fn you_would_roll(_: &dyn Query, me: &Asker, player: PlayerId) -> bool {
    player == me.controller
}

/// "Target creature you control gets +2/+0 and gains menace until end of turn" (CR 702.111).
fn it_gets_two_power_and_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 2, 0, Keyword::Menace)
}

pub static CARD: CardDef = CardDef {
    dice_rules: &[you_would_roll],
    abilities: &[
        class::level_two("{1}{R}", "{1}{R}: Level 2"),
        triggered(
            when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a_die),
            it_gets_two_power_and_menace,
            "Whenever you roll one or more dice, target creature you control gets +2/+0 and gains menace until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL])
        .once_per_batch()
        .only_if(class::level_at_least::<2>),
        class::level_three("{2}{R}", "{2}{R}: Level 3"),
    ],
    statics: &[static_ability(Layer::Ability, class::your_creatures_at_level::<3>, statics::have_haste, "Creatures you control have haste.")],
    ..oracle::BARBARIAN_CLASS
};
