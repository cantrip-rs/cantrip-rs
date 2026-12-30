use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

const WAR: u8 = 0;
const PEACE: u8 = 1;

/// "As this creature enters, each player chooses war or peace." (CR 614.12a)
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::each_player_chooses_option_as_enters(g, entering, &CARD)
}

/// "Creatures controlled by players who chose" `WORD`: this one too.
fn creatures_of_players_who_chose<const WORD: u8>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && choose::player_chose_in_layers(q, source, &CARD, q.controller(affected), WORD)
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["War", "Peace"],
    statics: &[
        static_ability(
            Layer::PtModify,
            creatures_of_players_who_chose::<WAR>,
            plus_pt::<3, 0>,
            "Creatures controlled by players who chose war get +3/+0.",
        ),
        static_ability(
            Layer::PtModify,
            creatures_of_players_who_chose::<PEACE>,
            plus_pt::<0, 3>,
            "Creatures controlled by players who chose peace get +0/+3.",
        ),
    ],
    ..oracle::ARCHANGEL_OF_STRIFE
};
