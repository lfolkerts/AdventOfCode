
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>

FILE *fptr;

int main()
{// Open a file in read mode
	fptr = fopen("../files/day1.txt", "r");
	if(fptr == NULL)
	{
		return 0 ;
	}
	int16_t pos = 50;
	uint16_t fixzeros = 0 ;
	uint16_t zeros = 0 ;
	size_t len = 8 ;
	char* line = NULL ; 
	ssize_t read = getline(&line, &len, fptr) ;

	while(read > 2)
	{
		int num = atoi(&line[1]) ;
		if(line[0] == 'R')
		{
			printf("Pos: %d\tR: %d", pos, num) ;
			pos += num ;
			for(; pos >= 100; zeros++)
			{ pos -= 100 ; }
			printf("\tPos: %d\tZeros: %d\r\n", pos, zeros) ;
		}	
		else //if (line[1] == 'L')
		{
			printf("Pos: %d\tL: %d", pos, num) ;
			if(pos == 0){ zeros-- ; }
			pos -= num ; 
			for(; pos <= 0; zeros++)
			{ pos += 100 ; }
			printf("\tPos: %d\tZeros: %d\r\n", pos%100, zeros) ;
	 	}	
		pos %= 100 ;
		if(pos == 0){ fixzeros++ ; }
		read = getline(&line, &len, fptr) ;
	}

	printf("Zeros: %d %d \r\n", zeros, fixzeros) ;

	fclose(fptr);
	return 0 ;
}
