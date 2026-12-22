use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::triggers::YOU_DRAW_YOUR_SECOND_CARD;
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying (This creature can't be blocked except by creatures with flying or reach.)",
    ],
    abilities: &[
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(YOU_DRAW_YOUR_SECOND_CARD, plus_one_counter_on_this, "Whenever you draw your second card each turn, put a +1/+1 counter on Blue Marvel."),
    ],
    ..oracle::BLUE_MARVEL_ADAM_BRASHEAR
};
