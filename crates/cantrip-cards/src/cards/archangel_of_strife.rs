use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

const WAR: u8 = 0;
const PEACE: u8 = 1;

/// "As this creature enters, each player chooses war or peace" (CR 614.12a, 607.2f): before it enters, each player in turn order
/// beginning with the one whose turn it is (CR 101.4), knowing the choices made before theirs (the 2011-09-22 rulings).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let words = g.words_as_enters(entering);
    let mut chosen = PlayersOptions::none(card);
    let players: Vec<PlayerId> = g.state().apnap().collect();
    for player in players {
        let options = [WAR, PEACE].map(|word| Label::Option(card, word).with_words(words)).to_vec();
        chosen.choose(player, choose::one_of_captured(g, player, entering.object, options)?);
    }
    entering.chosen_players_options = Some(chosen);
    Ok(())
}

/// "Creatures controlled by players who chose" `WORD` as this creature entered (CR 607.2f): this one too.
fn creatures_of_players_who_chose<const WORD: u8>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature)
        && q.state().chosen_players_options(q.linked_to(source)).is_some_and(|chosen| chosen.of(q.controller(affected)) == Some(WORD))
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
