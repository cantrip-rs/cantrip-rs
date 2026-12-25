use cantrip_api::*;
use cantrip_mechanics::{effects, graft::graft, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<4>),
    abilities: &[
        graft("Graft 4 (This creature enters with four +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)"),
        ability(
            cost("{1}").and(remove_kind_counters_among(CounterKind::PlusOne, 2, targets::filters::creature)),
            effects::draw_a_card,
            "{1}, Remove two +1/+1 counters from among creatures you control: Draw a card.",
        ),
    ],
    ..oracle::NOVIJEN_SAGES
};
