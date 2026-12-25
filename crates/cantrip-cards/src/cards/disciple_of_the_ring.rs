use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target_unless_pays::<2>, "Counter target noncreature spell unless its controller pays {2}.")
        .targets(&[targets::NONCREATURE_SPELL]),
    mode(effects::this_gets::<1, 1>, "This creature gets +1/+1 until end of turn."),
    mode(effects::tap_targets, "Tap target creature.").targets(&[targets::CREATURE]),
    mode(effects::untap_targets, "Untap target creature.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_ability(
        cost("{1}").and(exile_from_graveyard_of(1, |q, _, id| library::instant_or_sorcery_card(q, id))),
        &MODAL,
        "{1}, Exile an instant or sorcery card from your graveyard: Choose one —\n• Counter target noncreature spell unless its controller pays {2}.\n• This creature gets +1/+1 until end of turn.\n• Tap target creature.\n• Untap target creature.",
    )],
    ..oracle::DISCIPLE_OF_THE_RING
};
