//! What a seat knows of where its cards are in a library (`cantrip_ai::Knowledge`), through a shuffle that happens at the
//! same time as a move puts a card on an end of that library (CR 701.24g: the library is randomized except that card).
//! Positions are forced by scenarios, never seeds.

use std::path::Path;

use cantrip_ai::Knowledge;
use cantrip_engine::*;
use cantrip_script::GameScript;

const BOT1: PlayerId = PlayerId(0);
const BOT2: PlayerId = PlayerId(1);

fn play(script: GameScript) -> Game {
    cantrip_script::run(&script).map_err(|f| f.report).expect("plays").game
}

fn scenario(name: &str) -> Game {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenarios").join(format!("{name}.cantrip"));
    play(GameScript::load(&path).expect("the scenario loads"))
}

/// The one card of that name in `player`'s library.
fn in_library(game: &Game, player: PlayerId, name: &str) -> ObjectId {
    let found: Vec<ObjectId> =
        game.state.zone(Zone::library(player)).iter().copied().filter(|&id| game.cards.get(game.state.obj(id).card).name == name).collect();
    assert_eq!(found.len(), 1, "one {name} in the library");
    found[0]
}

/// Faithless Looting discards a Lightning Bolt and a Darksteel Colossus together: Library of Leng puts the Bolt on top of
/// Bot1's library and the Colossus is revealed and shuffled in, one move. The library is randomized except the Bolt, which
/// stays on top (CR 701.24g): Bot1 put it there and knows where it is. The Colossus was shuffled in, so nobody knows where
/// it is, though both seats know it is in the library (it was revealed). Bot2 never saw the Bolt.
#[test]
fn a_card_a_move_puts_on_top_of_a_library_the_same_move_shuffles_keeps_its_known_place() {
    let game = scenario("library-of-leng-one-card-stays-on-top-of-a-library-darksteel-colossus-shuffles");
    let bolt = in_library(&game, BOT1, "Lightning Bolt");
    let colossus = in_library(&game, BOT1, "Darksteel Colossus");
    assert_eq!(game.state.zone(Zone::library(BOT1))[0], bolt, "the Bolt is on top");
    let mine = Knowledge::of(&game, BOT1);
    assert_eq!(mine.knows(bolt), Some(true), "Bot1 knows the Bolt is on top of its library");
    assert_eq!(mine.knows(colossus), Some(false), "Bot1 knows the Colossus is in its library, not where");
    let theirs = Knowledge::of(&game, BOT2);
    assert_eq!(theirs.knows(bolt), None, "Bot2 never saw the Bolt");
    assert_eq!(theirs.knows(colossus), Some(false), "Bot2 saw the Colossus revealed, not where it was shuffled to");
}

/// Under Revelation, Bazaar of Baghdad discards a Lightning Bolt, an Island and a Darksteel Colossus together: Library of
/// Leng puts the Bolt and the Island on top, in the order Bot1 chooses and doesn't reveal (CR 401.4), and the Colossus is
/// shuffled in, which leaves the two on top (CR 701.24g). Bot1 knows where each is. Bot2 saw all three leave Bot1's revealed
/// hand for the library, so it knows they are there, but not in which order the two lie on top, nor where the Colossus went.
#[test]
fn cards_their_owner_arranged_on_top_of_a_library_the_same_move_shuffles_are_placed_for_the_owner_alone() {
    let text = "[Bot1 Deck]
Library of Leng
Black Lotus
Revelation
Bazaar of Baghdad
Lightning Bolt
Island
Plains
Darksteel Colossus
Forest
Swamp x10

[Bot2 Deck]
Island x20

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Pass
Bot2.Pass
Bot1.Battlefield.Black Lotus.Activate(Color: Green)
Bot1.Hand.Revelation.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Library of Leng.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Bazaar of Baghdad.Play
Bot1.Battlefield.Bazaar of Baghdad.Activate
Bot1.Pass
Bot1.Choose(Lightning Bolt; Island; Darksteel Colossus)
Bot1.Accept
Bot1.Accept
Bot1.Replace(Darksteel Colossus)
Bot1.Arrange(Island; Lightning Bolt)
";
    let game = play(GameScript::parse(text, "leng-arranged-and-shuffled").expect("parses"));
    let bolt = in_library(&game, BOT1, "Lightning Bolt");
    let island = in_library(&game, BOT1, "Island");
    let colossus = in_library(&game, BOT1, "Darksteel Colossus");
    assert_eq!(game.state.zone(Zone::library(BOT1))[..2], [island, bolt], "the Island and the Bolt are on top, as arranged");
    let mine = Knowledge::of(&game, BOT1);
    assert_eq!((mine.knows(island), mine.knows(bolt), mine.knows(colossus)), (Some(true), Some(true), Some(false)));
    let theirs = Knowledge::of(&game, BOT2);
    assert_eq!(
        (theirs.knows(island), theirs.knows(bolt), theirs.knows(colossus)),
        (Some(false), Some(false), Some(false)),
        "Bot2 knows the three are in the library, not where"
    );
}

/// Under Revelation, Brainstorm puts the Lightning Bolt and the Forest back on top of Bot1's library in the order Bot1
/// chose (CR 401.4: the owner arranges them and doesn't reveal the order), with no shuffle. Bot2 saw both leave the
/// revealed hand for the library, so it knows they are there, not which lies on top; Bot1 knows where each is.
#[test]
fn cards_put_back_together_in_an_order_their_owner_chose_are_placed_for_the_owner_alone() {
    let text = "[Bot1 Deck]
Black Lotus
Revelation
Island
Brainstorm
Lightning Bolt
Forest
Plains
Swamp x10

[Bot2 Deck]
Island x20

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Pass
Bot2.Pass
Bot1.Battlefield.Black Lotus.Activate(Color: Green)
Bot1.Hand.Revelation.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Island.Play
Bot1.Battlefield.Island.Activate
Bot1.Hand.Brainstorm.Cast
Bot1.Choose(Lightning Bolt; Forest)
";
    let game = play(GameScript::parse(text, "brainstorm-under-revelation").expect("parses"));
    let bolt = in_library(&game, BOT1, "Lightning Bolt");
    let forest = in_library(&game, BOT1, "Forest");
    assert_eq!(game.state.zone(Zone::library(BOT1))[..2], [forest, bolt], "the Forest, chosen last, is on top");
    let mine = Knowledge::of(&game, BOT1);
    assert_eq!((mine.knows(forest), mine.knows(bolt)), (Some(true), Some(true)));
    let theirs = Knowledge::of(&game, BOT2);
    assert_eq!((theirs.knows(forest), theirs.knows(bolt)), (Some(false), Some(false)), "Bot2 knows they are in the library, not where");
}

/// The same move, then a shuffle of its own (Evolving Wilds' search): the Bolt kept its place only through the shuffle of
/// the move that put it there, and this one loses it.
#[test]
fn a_later_shuffle_loses_the_place_a_card_kept_through_its_own_moves_shuffle() {
    let text = "[Shuffles]
Reverse

[Bot1 Deck]
Library of Leng
Black Lotus
Faithless Looting
Lightning Bolt
Darksteel Colossus
Evolving Wilds
Plains
Forest
Forest
Swamp x5
Plains x5

[Bot2 Deck]
Island x20

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Pass
Bot2.Pass
Bot1.Battlefield.Black Lotus.Activate(Color: Red)
Bot1.Hand.Library of Leng.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Faithless Looting.Cast
Bot1.Pass
Bot1.Choose(Lightning Bolt; Darksteel Colossus)
Bot1.Accept
Bot1.Replace(Darksteel Colossus)
";
    let before = play(GameScript::parse(text, "leng-then-shuffle-before").expect("parses"));
    let bolt = in_library(&before, BOT1, "Lightning Bolt");
    assert_eq!(before.state.zone(Zone::library(BOT1))[0], bolt, "the Bolt is on top");
    assert_eq!(Knowledge::of(&before, BOT1).knows(bolt), Some(true), "Bot1 knows the Bolt is on top");

    let after = play(
        GameScript::parse(
            &format!("{text}Bot1.Hand.Evolving Wilds.Play\nBot1.Battlefield.Evolving Wilds.Activate\nBot1.Search(Swamp)\n"),
            "leng-then-shuffle-after",
        )
        .expect("parses"),
    );
    let bolt = in_library(&after, BOT1, "Lightning Bolt");
    let mut folded = Knowledge::new(BOT1);
    folded.update(&before);
    folded.update(&after);
    assert_eq!(folded, Knowledge::of(&after, BOT1), "folded on, the knowledge is what a fold from scratch is");
    assert_eq!(folded.knows(bolt), Some(false), "after its own shuffle Bot1 knows the Bolt is in its library, not where");
}

/// Bot2 takes Bot1's Evercoat Ursine for a turn: it may look at the cards hideaway hid (CR 702.75a), and a seat knows what it
/// may look at. It counts the Taiga, still face down in exile, among the cards it has seen of Bot1.
#[test]
fn a_seat_knows_what_a_hideaway_permanent_it_took_control_of_hid() {
    let game = scenario("evercoat-ursine-stolen-for-a-turn-shows-its-hidden-cards-to-the-thief");
    let taiga = game.state.zone(Zone::exile(BOT1))[0];
    assert!(game.state.obj(taiga).face_down);
    let seen: Vec<CardId> = Knowledge::of(&game, BOT2).seen(BOT1).map(|(card, _)| card).collect();
    assert!(seen.contains(&game.state.obj(taiga).card), "Bot2 has seen the Taiga");
}
