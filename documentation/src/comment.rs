/*
@name comment
@param hello
@return
@example
*/
pub fn comment() {
    let hello = "Hello";
    println!("{hello}, World!");
}

/*
@name comment
@param int : 1er chiffre
@param int2 : 2eme chiffre
@return result en i32 : resultat de l'addition de int et int2
@example
pub fn add (int: i32, int2: i32) -> i32 {
    let result = int + int2;
    return result as i32;
}
*/
pub fn add (int: i32, int2: i32) -> i32 {
    let result = int + int2;
    return result as i32;
}
