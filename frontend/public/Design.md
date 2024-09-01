# Design du langage

## Type

```
int (32 bits, signé)
bigint (64 bits, signé)
unt (32 bits, non signé)
bigunt (64 bits, non signé)
bool (true, false)
float (32 bits)
double (64 bits)
char (8 bits, non signé)
Array_name[0, 1 , 2, ...] array
string = char[]
```

## Variable

```
var a:int = 2;
const b:int = 2;

optionnel :
static var a:int = 2;
static const b:int =2;
```

## Opération mathématique

```
+ Addition
- soustraction
/ division
* multiplication
^ puissance
% modulo
// division euclidienne

+=
-=
/=
*=
```

## Logique

```
&& ET
|| OU
! NOT
```

## Fonction

```
f variable_name(variable:type, variable2:type2):type_retour{
	...
}

optionnel :
static f variable_name(variable:type, variable2:type2):type_retour{
	...
}
```

## Class

```
class className {
	var variable:type;
	f variable_name(variable:type, variable2:type2):type_retour{
		...
	}
}
```

## If

```
if (bool) {
	...
}
```

## While

```
while (bool) {
	...
}
```

## For

```
for ( a in b ) {
	...
}
```

## Switch

```
switch(variable:type) {
	valeur_rechercher => {
			...
			return
		}
	valeur_rechercher => {
			...
			return
		}
	default => 0 // ça return directement 0
}
```

## Commentaire

```
// Single line
/* */ Multi line
```

## Documentation

```
Un bloc de commentaire au dessus d'un fonction -> Description de la fonction
/*
@name fonction_name
@param
@return
@example
*/
```
